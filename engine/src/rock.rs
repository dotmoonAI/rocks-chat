#![allow(non_snake_case)]
//! Rocks, in Rust. A straight port of DotMoon's rocks.js: same numbers, same rules.
//! No mouth, no squash, no jump, always a perfect circle. The AI picks the mood, nothing here guesses.
use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;
use crate::gear::{Gear, paint};
use regex::Regex;
use resvg::tiny_skia::Pixmap;

pub type V = [f64; 2];
/// One flat ball (radius 1). His eyes live on a hidden sphere, turned by yaw, pitch and roll.
#[repr(C)] #[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Pose { pub x: f64, pub y: f64, pub yaw: f64, pub pitch: f64, pub roll: f64, pub lidL: f64, pub lidR: f64, pub size: f64, pub happy: f64, pub split: f64, pub orb: f64,
    pub d0: f64, pub d1: f64, pub d2: f64, pub top: f64, pub low: f64, pub slant: f64, pub heart: f64, pub tear: f64, pub glass: f64 }
pub const N: usize = 20;
pub const REST: Pose = Pose { x: 0., y: 0., yaw: 0., pitch: 0., roll: 0., lidL: 1., lidR: 1., size: 1., happy: 0., split: 0., orb: 0., d0: 0., d1: 0., d2: 0., top: 0., low: 0., slant: 0., heart: 0., tear: 0., glass: 0. };
const YAW: usize = 2; const SPLIT: usize = 9; const ORB: usize = 10;
impl Pose { pub fn arr(&self) -> &[f64; N] { bytemuck::cast_ref(self) } fn arr_mut(&mut self) -> &mut [f64; N] { bytemuck::cast_mut(self) } }

fn sin(a: f64) -> f64 { a.sin() } fn cos(a: f64) -> f64 { a.cos() } fn pow(a: f64, b: f64) -> f64 { a.powf(b) } fn max(a: f64, b: f64) -> f64 { a.max(b) }
fn lerp(a: f64, b: f64, k: f64) -> f64 { a + (b - a) * k }
/// Like JavaScript's Math.round, which rounds halves up.
fn wrap(a: f64) -> f64 { a - TAU * (a / TAU + 0.5).floor() }
/// Symmetrical ease, for lids and the melt.
pub fn mj(p: f64) -> f64 { let p = p.clamp(0., 1.); p * p * p * (10. + p * (6. * p - 15.)) }
/// Critically damped: fast start, long soft landing.
fn spring(p: f64) -> f64 { if p <= 0. { 0. } else { 1. - (1. + 7. * p) * (-7. * p).exp() } }
pub fn clamp01(x: f64) -> f64 { x.clamp(0., 1.) }
macro_rules! clamp { ($x:expr) => { ($x).clamp(0., 1.) }; }
macro_rules! on { ($t:expr, $a:expr, $b:expr) => { on!($t, $a, $b, 0.4, 0.5) }; ($t:expr, $a:expr, $b:expr, $i:expr) => { on!($t, $a, $b, $i, 0.5) };
    ($t:expr, $a:expr, $b:expr, $i:expr, $o:expr) => { spring(($t - $a) / $i) - spring(($t - $b) / $o) }; }
macro_rules! wave { ($t:expr, $hz:expr) => { wave!($t, $hz, 0.) }; ($t:expr, $hz:expr, $late:expr) => { (($t - $late) * TAU * $hz).sin() }; }
macro_rules! blink { ($t:expr, $l:expr) => { blink_at($t, &$l, 0.24) }; ($t:expr, $l:expr, $len:expr) => { blink_at($t, &$l, $len) }; }
fn blink_at(t: f64, times: &[f64], len: f64) -> f64 { times.iter().fold(1., |o: f64, b| { let p = (t - b) / len; if p <= 0. || p >= 1. { o } else { o.min(if p < 0.4 { 1. - mj(p / 0.4) } else { mj((p - 0.4) / 0.6) }) } }) }
fn steps(t: f64, list: &[V], dur: f64) -> f64 { list[0][1] + list.windows(2).map(|w| (w[1][1] - w[0][1]) * spring((t - w[1][0]) / dur)).sum::<f64>() }
/// A feeling comes in, stays, and lets go.
fn up(t: f64, dur: f64) -> f64 { on!(t, 0., dur - 0.5 - 0.12, 0.42, 0.5) }

// How long each mood lasts, and what it does with the time and with how much he feels it (0 to 1).
#[rustfmt::skip]
const MOODS: &[(&str, f64, fn(f64, f64) -> Pose)] = &[
    ("happy", 2.6, |t, k| { let _ = t; Pose { happy: k, pitch: -0.14 * k, roll: 0.1 * wave!(t, 0.55) * k, x: 0.03 * wave!(t, 0.55, 0.1) * k, size: 1.0 + 0.05 * k, ..REST } }),
    ("laugh", 2.8, |t, k| { let _ = t; { let h = k * (1.0 - mj((t - 1.5) / 0.9) * 0.75); Pose { happy: k, pitch: -0.3 * k + 0.1 * wave!(t, 4.6) * h, y: 0.035 * wave!(t, 4.6, 0.03) * h, roll: 0.16 * k + 0.03 * wave!(t, 4.6, 0.06) * h, size: 1.0 + 0.05 * k, ..REST } } }),
    ("love", 3.2, |t, k| { let _ = t; Pose { heart: k, size: 1.0 + 0.2 * k + 0.07 * pow(max(0.0, wave!(t, 1.15)), 3.0) * k, roll: 0.13 * wave!(t, 0.4) * k, pitch: -0.08 * k, ..REST } }),
    ("excited", 2.6, |t, k| { let _ = t; Pose { size: 1.0 + 0.2 * k, pitch: -0.16 * k + 0.05 * wave!(t, 3.4) * k, roll: 0.1 * wave!(t, 1.7) * k, x: 0.04 * wave!(t, 1.7, 0.05) * k, y: 0.02 * wave!(t, 3.4) * k, ..REST } }),
    ("party", 3.4, |t, k| { let _ = t; Pose { yaw: TAU * mj((t - 0.15) / 1.15), happy: on!(t, 1.1, 2.7, 0.3, 0.45), roll: 0.22 * wave!(t, 0.95) * k, x: 0.1 * wave!(t, 0.95, 0.08) * k, size: 1.0 + 0.06 * k, ..REST } }),
    ("proud", 2.8, |t, k| { let _ = t; Pose { pitch: -0.34 * k, roll: -0.06 * k, lidL: 1.0 - k, lidR: 1.0 - k, size: 1.0 + 0.05 * k, y: -0.02 * k, ..REST } }),
    ("smug", 2.8, |t, k| { let _ = t; Pose { top: 0.42 * k, low: 0.22 * k, yaw: 0.24 * k, roll: 0.12 * k, pitch: -0.12 * k, ..REST } }),
    ("wink", 1.9, |t, k| { let _ = t; Pose { lidR: 1.0 - on!(t, 0.34, 0.82, 0.16, 0.24), roll: 0.15 * k, yaw: 0.1 * k, size: 1.0 + 0.05 * k, ..REST } }),
    ("cool", 2.6, |t, k| { let _ = t; Pose { top: 0.5 * k, pitch: -0.1 * k + 0.13 * on!(t, 0.7, 1.05, 0.3, 0.4), roll: -0.08 * k, yaw: -0.12 * k, ..REST } }),
    ("thanks", 2.8, |t, k| { let _ = t; Pose { happy: k, pitch: 0.3 * on!(t, 0.25, 1.25, 0.5, 0.6) - 0.05 * k, y: 0.05 * on!(t, 0.3, 1.25, 0.5, 0.6), roll: 0.05 * k, ..REST } }),
    ("relieved", 2.8, |t, k| { let _ = t; Pose { lidL: 1.0 - on!(t, 0.1, 1.5, 0.4, 0.5), lidR: 1.0 - on!(t, 0.1, 1.5, 0.4, 0.5), pitch: -0.18 * on!(t, 0.0, 0.6, 0.4, 0.7) + 0.14 * on!(t, 0.8, 1.9, 0.8, 0.7), y: 0.04 * on!(t, 0.8, 1.9, 0.8, 0.7), happy: on!(t, 1.75, 2.3, 0.3, 0.4), ..REST } }),
    ("calm", 3.2, |t, k| { let _ = t; Pose { low: 0.26 * k, top: 0.18 * k, y: 0.02 * wave!(t, 0.35) * k, roll: 0.05 * wave!(t, 0.35) * k, ..REST } }),
    ("surprised", 2.2, |t, k| { let _ = t; Pose { size: 1.0 + 0.26 * k, pitch: -0.12 * k, y: -0.03 * k, ..REST } }),
    ("shocked", 2.6, |t, k| { let _ = t; Pose { size: 1.0 + 0.34 * k, x: 0.012 * wave!(t, 9.0) * k, yaw: 0.02 * wave!(t, 9.0) * k, pitch: -0.05 * k, lidL: blink!(t, [1.3, 1.62]), lidR: blink!(t, [1.3, 1.62]), ..REST } }),
    ("curious", 2.8, |t, k| { let _ = t; Pose { roll: 0.27 * k, yaw: 0.2 * k, pitch: -0.1 * k, size: 1.0 + 0.1 * k, lidL: blink!(t, [1.25]), lidR: blink!(t, [1.25]), ..REST } }),
    ("confused", 3.0, |t, k| { let _ = t; Pose { roll: 0.24 * (on!(t, 0.05, 1.1, 0.4, 0.45) - on!(t, 1.35, 2.4, 0.4, 0.45)), yaw: 0.14 * (on!(t, 0.05, 1.1, 0.4, 0.45) - on!(t, 1.35, 2.4, 0.4, 0.45)), top: 0.22 * k, slant: -0.5 * k, lidL: blink!(t, [1.2]), lidR: blink!(t, [1.2]), ..REST } }),
    ("hmm", 3.0, |t, k| { let _ = t; Pose { yaw: 0.3 * k, pitch: -0.32 * k, roll: 0.08 * k, low: 0.2 * k, top: 0.12 * k, lidL: blink!(t, [1.5]), lidR: blink!(t, [1.5]), ..REST } }),
    ("focused", 2.8, |t, k| { let _ = t; Pose { top: 0.3 * k, low: 0.24 * k, slant: 0.4 * k, pitch: 0.1 * k, size: 1.0 + 0.04 * k, ..REST } }),
    ("idea", 2.4, |t, k| { let _ = t; Pose { pitch: -0.26 * k, size: 1.0 + 0.24 * k, y: -0.04 * k, lidL: blink!(t, [0.03], 0.34), lidR: blink!(t, [0.03], 0.34), roll: 0.06 * wave!(t, 1.3) * k, ..REST } }),
    ("determined", 2.4, |t, k| { let _ = t; Pose { slant: 0.85 * k, top: 0.24 * k, pitch: 0.06 * k - 0.1 * on!(t, 0.5, 1.5, 0.3, 0.5), size: 1.0 + 0.08 * k, ..REST } }),
    ("sad", 3.2, |t, k| { let _ = t; Pose { slant: -1.0 * k, top: 0.3 * k, pitch: 0.24 * k, roll: -0.09 * k, y: 0.04 * k, size: 1.0 + 0.04 * k, ..REST } }),
    ("cry", 3.8, |t, k| { let _ = t; Pose { slant: -1.1 * k, top: 0.26 * k, low: 0.1 * k, pitch: 0.12 * k + 0.025 * wave!(t, 3.2) * k, y: 0.03 * k, size: 1.0 + 0.12 * k, tear: clamp!((t - 0.5) / 2.5), ..REST } }),
    ("sorry", 3.0, |t, k| { let _ = t; Pose { slant: -0.9 * k, top: 0.26 * k, pitch: 0.3 * on!(t, 0.1, 1.3, 0.5, 0.7) + 0.02 * k, roll: 0.12 * k, size: 1.0 + 0.12 * on!(t, 1.5, 2.3, 0.4, 0.4), ..REST } }),
    ("worried", 2.8, |t, k| { let _ = t; Pose { slant: -0.8 * k, top: 0.16 * k, size: 1.0 + 0.1 * k, yaw: 0.22 * (on!(t, 0.3, 0.95, 0.3, 0.3) - on!(t, 1.15, 1.9, 0.3, 0.4)), y: 0.01 * wave!(t, 5.0) * k, ..REST } }),
    ("scared", 2.8, |t, k| { let _ = t; Pose { size: 1.0 - 0.24 * k, slant: -0.5 * k, top: 0.06 * k, x: 0.018 * wave!(t, 8.0) * k, roll: 0.02 * wave!(t, 8.0, 0.03) * k, pitch: 0.1 * k, y: 0.05 * k, ..REST } }),
    ("shy", 3.0, |t, k| { let _ = t; Pose { yaw: -0.5 * k, pitch: 0.2 * k, roll: -0.16 * k, low: 0.2 * k, lidL: 1.0 - 0.9 * on!(t, 1.2, 1.7, 0.2, 0.3), lidR: 1.0 - 0.9 * on!(t, 1.2, 1.7, 0.2, 0.3), size: 1.0 + 0.06 * k, ..REST } }),
    ("awkward", 3.0, |t, k| { let _ = t; Pose { yaw: 0.55 * (on!(t, 0.2, 1.2, 0.25, 0.3) - on!(t, 1.35, 2.3, 0.25, 0.4)), pitch: -0.04 * k, size: 1.0 - 0.1 * k, ..REST } }),
    ("angry", 2.8, |t, k| { let _ = t; Pose { slant: 1.25 * k, top: 0.34 * k, pitch: 0.14 * k, x: 0.008 * wave!(t, 10.0) * k, size: 1.0 + 0.06 * k, ..REST } }),
    ("annoyed", 2.6, |t, k| { let _ = t; Pose { top: 0.5 * k, slant: 0.35 * k, yaw: -0.3 * k, pitch: 0.04 * k, ..REST } }),
    ("eyeroll", 2.4, |t, k| { let _ = t; { let a = mj((t - 0.2) / 1.25) * PI; Pose { yaw: -0.42 * cos(a) * k, pitch: -0.42 * sin(a) * k, top: 0.22 * k, roll: 0.05 * k, ..REST } } }),
    ("suspicious", 3.0, |t, k| { let _ = t; Pose { top: 0.44 * k, low: 0.36 * k, yaw: 0.4 * (on!(t, 0.3, 1.2, 0.5, 0.5) - on!(t, 1.4, 2.3, 0.5, 0.4)), roll: 0.05 * k, ..REST } }),
    ("bored", 3.2, |t, k| { let _ = t; Pose { top: 0.56 * k, pitch: 0.1 * k, roll: 0.17 * on!(t, 0.4, 2.3, 0.9, 0.5), yaw: 0.12 * k, ..REST } }),
    ("sleepy", 4.0, |t, k| { let _ = t; { let o = 1.0 - 0.55 * k - 0.45 * on!(t, 1.0, 1.7, 0.5, 0.2) - 0.45 * on!(t, 2.3, 3.2, 0.5, 0.3); Pose { lidL: clamp!(o), lidR: clamp!(o), pitch: 0.3 * on!(t, 0.9, 1.75, 0.8, 0.16) + 0.26 * on!(t, 2.3, 3.2, 0.7, 0.3), roll: 0.07 * k, ..REST } } }),
    ("dizzy", 3.0, |t, k| { let _ = t; Pose { yaw: 0.3 * cos(t * TAU * 1.15) * k, pitch: 0.3 * sin(t * TAU * 1.15) * k, roll: 0.16 * sin(t * TAU * 1.15 - 0.8) * k, x: 0.05 * wave!(t, 1.15, 0.2) * k, top: 0.2 * k, ..REST } }),
    ("yuck", 2.4, |t, k| { let _ = t; Pose { low: 0.4 * k, top: 0.34 * k, slant: 0.5 * k, yaw: -0.42 * k, roll: -0.12 * k, x: -0.05 * k, ..REST } }),
    ("hungry", 2.6, |t, k| { let _ = t; Pose { size: 1.0 + 0.2 * k, pitch: 0.18 * k, low: 0.1 * k, x: 0.03 * wave!(t, 0.8) * k, yaw: 0.16 * wave!(t, 0.8) * k, ..REST } }),
];

pub const INF: f64 = f64::INFINITY;
/// Name, length, plays once.
const ANIMS: &[(&str, f64, bool)] = &[("idle", 11., false), ("think", INF, false), ("search", 7.4, false), ("away", INF, false), ("spin", 2.3, true), ("nod", 3.3, true), ("no", 2.3, true), ("done", 3., true)];
pub fn names() -> impl Iterator<Item = &'static str> { ANIMS.iter().map(|a| a.0).chain(MOODS.iter().map(|m| m.0)) }
/// Length and whether it plays once. None: he has no such animation.
pub fn info(name: &str) -> Option<(&'static str, f64, bool)> { ANIMS.iter().find(|a| a.0 == name).copied().or_else(|| MOODS.iter().find(|m| m.0 == name).map(|m| (m.0, m.1, true))) }

pub fn sample(name: &str, t: f64) -> Pose {
    let (name, dur, once) = info(name).expect("unknown animation");
    let t = if once { t.min(dur) } else if dur.is_finite() { t.rem_euclid(dur) } else { t };
    match name { "idle" => idle(t), "think" => think(t), "search" => search(t), "away" => { let k = mj(t / 0.7); Pose { yaw: PI * k, roll: 0.05 * (k * PI).sin(), y: 0.012 * (t * 1.6).sin() * k, ..REST } }
        "spin" => { let wind = on!(t, 0.02, 0.32, 0.45, 0.5); let x = clamp!((t - 0.3) / 1.25); let turn = mj(1. - (1. - x).powf(1.35)); let o = blink!(t, [1.5]);
            Pose { yaw: TAU * turn - 0.24 * wind, roll: -0.05 * wind + 0.07 * (turn * PI).sin(), lidL: o, lidR: o, ..REST } }
        "nod" => { let glad = on!(t, 0., 2.62, 0.5, 0.6); let dip = |u: f64| { let n = u.floor(); if !(0. ..=2.).contains(&n) { 0. } else { [1., 0.92, 0.6][n as usize] * (0.5 - 0.5 * (TAU * u).cos()) } };
            let (d, late) = (dip((t - 0.28) / 0.76), dip((t - 0.36) / 0.76)); Pose { pitch: -0.24 * glad + 0.36 * d, y: -0.025 * glad + 0.055 * late, roll: 0.035 * glad, happy: glad, size: 1. + 0.06 * glad, ..REST } }
        "no" => { let env = mj((t - 0.1) / 0.3) * (1. - mj((t - 0.7) / 0.85)); let a = (t - 0.1) * TAU * 2.1; let o = (1. - mj((t - 0.01) / 0.15)).max(mj((t - 1.5) / 0.3));
            Pose { yaw: 0.42 * a.sin() * env, x: 0.05 * (a - 0.5).sin() * env, roll: 0.07 * (a - 0.9).sin() * env, pitch: 0.1 * on!(t, 0.05, 1.35, 0.5, 0.6), lidL: o, lidR: o, ..REST } }
        "done" => { let glad = on!(t, 0.3, 2.05, 0.5, 0.45); let tilt = on!(t, 0.3, 1.75, 1.1, 1.2); let o = blink!(t, [0.04], 0.55).min(blink!(t, [2.12]));
            Pose { happy: glad, roll: 0.2 * tilt, x: 0.04 * tilt, pitch: 0.1 * on!(t, 0.04, 0.4) - 0.1 * tilt, yaw: 0.1 * tilt, size: 1. + 0.06 * glad, lidL: o, lidR: o, ..REST } }
        _ => { let m = MOODS.iter().find(|m| m.0 == name).unwrap(); (m.2)(t, up(t, dur)) } }
}
/// Calm and a bit curious: uneven glances over a slow float. Never fully parked.
fn idle(t: f64) -> Pose {
    let yaw = [[0., 0.], [1.3, 0.34], [2.9, 0.25], [4.1, -0.38], [6.4, -0.05], [7.7, 0.14], [9.7, 0.]]; let pitch = [[0., 0.], [1.3, -0.14], [2.9, 0.08], [4.1, -0.22], [6.4, 0.02], [7.7, -0.28], [9.7, 0.]];
    let o = blink!(t, [1.24, 3.5, 4.04, 6.34, 6.62, 9.64]); let s = |k: f64| (t * TAU * k / 11.).sin(); let lag = steps(t - 0.08, &yaw, 0.95);
    Pose { y: 0.022 * s(3.), yaw: steps(t, &yaw, 0.42) + 0.018 * s(5.), pitch: steps(t, &pitch, 0.42) + 0.014 * s(4.), roll: lag * 0.22, x: lag * 0.06, lidL: o, lidR: o, ..REST }
}
/// Looks up, winds back, whips round once and throws himself out into three dots.
fn think(t: f64) -> Pose {
    let wind = mj(t / 0.5) - mj((t - 0.5) / 0.55); let x = clamp!((t - 0.42) / 0.98); let whip = x.powi(5); let left = (-4.6 * (t - 1.16).max(0.)).exp(); let amp = mj((t - 2.2) / 0.55);
    let d = |i: f64| { let u = ((t - 2.3 - i * 0.19) / 1.35).rem_euclid(1.); if u < 0.62 { -0.17 * amp * (0.5 - 0.5 * (TAU * u / 0.62).cos()) } else { 0. } };
    let o = blink!(t, [0.02], 0.3) * (1. - 0.22 * wind);
    Pose { yaw: TAU * whip - 0.3 * wind, pitch: -0.3 * mj(t / 0.45) * (1. - mj((t - 0.95) / 0.4)), roll: -0.12 * wind + 0.1 * mj((t - 0.75) / 0.3), x: -0.06 * wind + 0.05 * on!(t, 0.95, 1.2, 0.3, 0.4), size: 1. + 0.05 * wind,
        lidL: o, lidR: o, split: mj((t - 0.98) / 0.62), orb: if t < 1.16 { 0. } else { -TAU * left }, d0: d(0.), d1: d(1.), d2: d(2.), ..REST }
}
/// Looks one side, then the other, rolls all the way round, finds a page and reads two lines of it.
fn search(t: f64) -> Pose {
    let look = [[0., 0.], [0.15, -0.52], [1.15, 0.5]]; let read = [[3.55, 0.], [4.35, 0.3], [4.75, 0.58], [5.2, 0.], [5.6, 0.3], [6., 0.58], [6.75, 0.29]]; let round = mj((t - 2.15) / 1.25);
    let yaw = steps(t, &look, 0.34) + (TAU - 0.79) * round + steps(t, &read, 0.24); let tilt = steps(t - 0.08, &look, 0.7) * (1. - round);
    let (doubt, aha, reads) = (on!(t, 1.6, 2.5, 0.35, 0.4), on!(t, 3.05, 3.75, 0.4, 0.5), on!(t, 4.1, 6.5, 0.4, 0.5)); let o = blink!(t, [0.12, 1.12, 3.95, 5.16, 6.7]);
    Pose { yaw, pitch: steps(t, &[[0., 0.], [0.15, -0.1], [1.15, -0.16], [2.2, 0.], [4.1, 0.1], [5.2, 0.24], [6.75, 0.]], 0.36), roll: tilt * 0.24 + 0.1 * (round * PI).sin(), x: tilt * 0.08, size: 1. + 0.13 * aha,
        top: 0.26 * doubt + 0.1 * reads, low: 0.24 * doubt + 0.12 * reads, lidL: o, lidR: o, glass: 1., ..REST }
}

fn ring(x: f64, y: f64, r: f64) -> Vec<V> { (0..96).map(|i| { let a = i as f64 / 96. * TAU; [x + r * a.cos(), y + r * a.sin()] }).collect() }
/// The body: one ball that can melt into three, joined by liquid necks.
pub fn outlines(p: &Pose) -> (Vec<Vec<V>>, f64) {
    let q = clamp!(p.split); let r0 = lerp(1., 0.22, q); let r1 = lerp(0.5, 0.22, q); let (turn, far) = (p.orb.cos(), p.orb.sin()); let x_ = 0.7 * q * (1. + 0.16 * far.abs()); let d = [p.d0, p.d1, p.d2].map(|d| d * mj((q - 0.7) / 0.3));
    let balls = [[-x_ * turn, r1 * (1. + 0.2 * far * q)], [0., r0], [x_ * turn, r1 * (1. - 0.2 * far * q)]]; let k = 2.7 * q * (1. - q) + 0.2 * q * mj(far.abs() * 1.6);
    if q < 0.001 { return (vec![ring(0., 0., 1.)], r0); }
    if k < 0.02 { return (balls.iter().zip(d).map(|(b, d)| ring(b[0], d, b[1])).collect(), r0); }
    let smin = |a: f64, b: f64| { let h = clamp!(0.5 + 0.5 * (b - a) / k); b + (a - b) * h - k * h * (1. - h) };
    let f = |x: f64, y: f64| { let [a, b, c] = balls.map(|o| (x - o[0]).hypot(y) - o[1]); smin(smin(a, c), b) };
    let root = |g: &dyn Fn(f64) -> f64, mut a: f64, mut b: f64| { for _ in 0..26 { let m = (a + b) / 2.; if g(m) < 0. { a = m } else { b = m } } a };
    let lift = |x: f64| { let u = x.abs() / x_; lerp(d[1], if x < 0. { d[0] } else { d[2] }, lerp(mj(u), mj((u - 0.32) / 0.36), mj((q - 0.86) / 0.08))) };
    let (e, n, m) = (1.3, 260, 72); let mut shapes = vec![]; let mut start = None;
    for i in 1..=n {
        let a = -e + 2. * e * (i - 1) as f64 / n as f64; let b = -e + 2. * e * i as f64 / n as f64; let (ia, ib) = (f(a, 0.) < 0., f(b, 0.) < 0.);
        if !ia && ib { start = Some(root(&|x| f(x, 0.), b, a)); }
        if ia && !ib && let Some(s) = start.take() {
            let end = root(&|x| f(x, 0.), a, b);
            let top: Vec<V> = (0..=m).map(|j| { let x = (s + end) / 2. - (end - s) / 2. * (j as f64 / m as f64 * PI).cos(); [x, if f(x, 0.) < 0. { root(&|y| f(x, y), 0., e) } else { 0. }] }).collect();
            shapes.push(top.iter().map(|v| [v[0], lift(v[0]) - v[1]]).chain(top.iter().rev().map(|v| [v[0], lift(v[0]) + v[1]])).collect());
        }
    }
    (shapes, r0)
}

/// One eye as a thick line with round ends: a circle when open, a soft curve when shut or smiling.
fn eye(o: f64, size: f64, p: &Pose, side: f64) -> Vec<V> {
    let Pose { happy, top, low, slant, heart, .. } = *p; const M: usize = 48;
    let big = 0.235 * size; let r = lerp(lerp(0.058, big, o), 0.072, happy); let w = r.max(lerp(big * (1. + 0.1 * (1. - o)), big * 1.14, happy)); let l = w - r;
    let bend = lerp(-0.05 * (1. - o), 0.13, happy) * (l / 0.175).powi(2).min(1.); let sag = bend.abs() + 1e-5; let rad = (l * l + sag * sag) / (2. * sag); let open = (l / rad).min(1.).asin(); let dir = if bend < 0. { -1. } else { 1. };
    let at = |m: f64| [rad * (m * open).sin(), dir * (rad * (1. - (m * open).cos()) - sag / 2.)]; let nor = |m: f64| dir * m * open;
    let u = |i: usize| i as f64 / M as f64; let mut out: Vec<V> = Vec::with_capacity(200);
    for i in 0..=M { let m = -1. + 2. * u(i); let (q, a) = (at(m), nor(m)); out.push([q[0] + r * a.sin(), q[1] - r * a.cos()]); }
    for i in 1..M { let a = nor(1.) - PI / 2. + PI * u(i); let q = at(1.); out.push([q[0] + r * a.cos(), q[1] + r * a.sin()]); }
    for i in (0..=M).rev() { let m = -1. + 2. * u(i); let (q, a) = (at(m), nor(m)); out.push([q[0] - r * a.sin(), q[1] + r * a.cos()]); }
    for i in 1..M { let a = nor(-1.) + PI / 2. + PI * u(i); let q = at(-1.); out.push([q[0] + r * a.cos(), q[1] + r * a.sin()]); }
    if heart > 0.01 { let s = big * 1.16; for q in &mut out { let a = q[1].atan2(q[0]) + PI / 2.; let u = a.sin(); let hx = s * 1.02 * u * u * u;
        let hy = -s * 0.92 * (0.82 * a.cos() - 0.36 * (2. * a).cos() - 0.13 * (3. * a).cos() - 0.04 * (4. * a).cos()) + s * 0.04; *q = [lerp(q[0], hx, heart), lerp(q[1], hy, heart)]; } }
    // lids are soft cuts, never a corner
    let lids = o * (1. - happy); let soft = |a: f64, b: f64, w: f64| { let h = clamp!(0.5 + 0.5 * (a - b) / w); b + (a - b) * h + w * h * (1. - h) };
    if lids > 0.02 && (top > 0.004 || low > 0.004 || slant.abs() > 0.004) { for q in &mut out { let w = big * 0.3 * lids; let tilt = -side * slant * 0.62 * q[0];
        let hi = -big * 1.3 + 2.1 * big * top * lids + tilt * lids; let lo = big * 1.3 - 2. * big * low * lids; q[1] = soft(q[1], hi, w); q[1] = -soft(-q[1], -lo.max(hi + 0.07), w); } }
    let cut = clamp!(heart.max(lids * top.max(low).max(slant.abs()) * 6.)); if cut < 0.01 { return out; }
    // even steps round the outline, then a gentle average: every corner comes out round
    const N: usize = 120; let len = out.len(); let mut far = vec![0.]; for i in 1..=len { let (a, b) = (out[i - 1], out[i % len]); far.push(far[i - 1] + (b[0] - a[0]).hypot(b[1] - a[1])); }
    let all = far[len]; let mut j = 0; let even: Vec<V> = (0..N).map(|i| { let d = all * i as f64 / N as f64; while far[j + 1] < d { j += 1; } let (a, b) = (out[j], out[(j + 1) % len]); let g = far[j + 1] - far[j]; let u = (d - far[j]) / if g == 0. { 1. } else { g }; [lerp(a[0], b[0], u), lerp(a[1], b[1], u)] }).collect();
    let k = ((N as f64 * 0.062 / all + 0.5).floor()).clamp(1., 9.) as isize;
    (0..N as isize).map(|i| { let (mut x, mut y, mut z) = (0., 0., 0.); for n in -k..=k { let g = 1. + (PI * n as f64 / (k + 1) as f64).cos(); let q = even[(i + n).rem_euclid(N as isize) as usize]; x += q[0] * g; y += q[1] * g; z += g; } [x / z, y / z] }).collect()
}

/// a, b, c, d, e, f as in canvas and SVG.
#[derive(Clone, Copy, Debug)] pub struct Mat(pub [f64; 6]);
impl Mat {
    pub fn new(x: f64, y: f64, r: f64) -> Self { Mat([r, 0., 0., r, x, y]) }
    fn mul(self, n: [f64; 6]) -> Self { let m = self.0; Mat([m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]]) }
    fn go(self, x: f64, y: f64) -> Self { self.mul([1., 0., 0., 1., x, y]) }
    fn turn(self, a: f64) -> Self { self.mul([a.cos(), a.sin(), -a.sin(), a.cos(), 0., 0.]) }
    fn scale(self, x: f64, y: f64) -> Self { self.mul([x, 0., 0., y, 0., 0.]) }
    pub fn at(&self, p: V) -> V { let m = self.0; [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]] }
}
pub type Rgb = [u8; 3];
/// One thing to paint, in order. Points are in his own units, `m` puts them on the screen.
#[derive(Clone, Debug)] pub struct Op { pub pts: Vec<V>, pub m: Mat, pub color: Rgb, pub alpha: f64, /// Line width in his units. None: filled.
    pub line: Option<f64>, /// Keep it inside the ball of this radius.
    pub inside: Option<f64> }
pub fn luma(c: Rgb) -> f64 { (c[0] as f64 * 0.3 + c[1] as f64 * 0.59 + c[2] as f64 * 0.11) / 255. }
fn quad(a: V, b: V, c: V) -> Vec<V> { (0..=16).map(|i| { let t = i as f64 / 16.; [0, 1].map(|k| (1. - t) * (1. - t) * a[k] + 2. * t * (1. - t) * b[k] + t * t * c[k]) }).collect() }

/// The magnifying glass on one eye. Four hand drawings one after the other, so the line boils. It goes round with him.
fn lens(ops: &mut Vec<Op>, m: Mat, p: &Pose, body: Rgb, r0: f64, show: f64, time: f64, behind: bool) {
    let k = p.glass * show; let lon = wrap(p.yaw + 0.38); let lat = p.pitch - 0.06; if k < 0.02 || (lon.cos() > 0.) == behind { return; }
    let n = (time * 8.).floor().rem_euclid(4.); let wob = |a: f64| 0.05 * (2. * a + n * 1.9).sin() + 0.035 * (3. * a + n * 2.7).sin(); let ink = if body[0] > 200 && body[1] < 175 { [0x3d, 0x5b, 0xff] } else { [0xff, 0x6b, 0x4a] };
    let m = m.go(p.x, p.y).turn(p.roll).go(1.08 * r0 * lon.sin() * lat.cos(), 1.08 * r0 * lat.sin()).scale(lon.cos().abs().max(0.22) * k * r0, k * r0);
    let hoop: Vec<V> = (0..=40).map(|i| { let u = i as f64 / 40.; let a = 1.24 + u * (TAU + 0.22); let q = 0.375 * (1. + wob(a)) + 0.012 * u; [q * a.cos(), q * a.sin()] }).collect();
    let mut put = |pts: Vec<V>, color, alpha, line| ops.push(Op { pts, m, color, alpha, line, inside: None });
    put(hoop.clone(), [125, 200, 255], 0.2, None); put(hoop, ink, 1., Some(0.088 + 0.008 * (n % 2.)));
    let h = PI - 1.98 + 0.035 * (n * 2.3).sin(); let at = |d: f64, s: f64| [d * h.cos() - s * h.sin(), d * h.sin() + s * h.cos()];
    put(quad(at(0.47, 0.), at(0.64, 0.03 * (n * 1.7 + 1.).sin()), at(0.8, 0.012 * (n * 2.1).cos())), ink, 1., Some(0.155 + 0.012 * ((n + 1.) % 3.)));
    let (r, a, b) = (0.25 + 0.01 * (n * 2.).sin(), 3.55 + 0.06 * (n * 3.).sin(), 4.35 + 0.06 * (n * 2.).cos()); put((0..=16).map(|i| { let a = lerp(a, b, i as f64 / 16.); [r * a.cos(), r * a.sin()] }).collect(), [255; 3], 0.85, Some(0.05));
}

/// Draws him once, without what he wears. 1 unit is the radius of the ball, and 0,0 is its middle. What he wears goes before the op with the returned number.
pub fn draw(base: Mat, p: &Pose, body: Rgb, time: f64) -> (Vec<Op>, usize) {
    let (shapes, r0) = outlines(p); let melt = clamp!(p.split); let show = 1. - mj(melt / 0.5); let ink = if luma(body) < 0.42 { [0xf4; 3] } else { [0x1d; 3] }; let mut ops = vec![];
    lens(&mut ops, base, p, body, r0, show, time, true);
    let m = base.go(p.x, p.y); let level = m.turn(p.roll * (1. - mj(melt)));                  // the row of dots stays level
    for pts in shapes { ops.push(Op { pts, m: level, color: body, alpha: 1., line: None, inside: None }); }
    if show > 0.02 {
        let m = m.turn(p.roll); let half = PI / 2.;
        for side in [-1., 1.] {
            let mid = wrap(p.yaw + side * 0.38); if mid.abs() > half + 0.3 { continue; }         // round the back
            let pts = eye(if side < 0. { p.lidL } else { p.lidR }, p.size * show * if side > 0. { 1. + 0.22 * p.glass } else { 1. }, p, side).into_iter().map(|q| { let lon = (mid + q[0]).clamp(-half, half); let lat = p.pitch - 0.06 + q[1]; [r0 * lon.sin() * lat.cos(), r0 * lat.sin()] }).collect();
            ops.push(Op { pts, m, color: ink, alpha: 1., line: None, inside: Some(r0) });
        }
        if p.tear > 0.001 && p.tear < 1. {
            let q = p.tear; let grow = mj(q / 0.22) * (1. - mj((q - 0.82) / 0.18)); let lon = p.yaw + 0.38 + 0.13; let lat = p.pitch + 0.14 + 0.62 * ((q - 0.2).max(0.) / 0.8).powf(1.6); let (x, y) = (r0 * lon.sin() * lat.cos(), r0 * lat.sin()); let r = 0.092 * grow;
            let pts = (0..=40).map(|i| { let a = i as f64 / 40. * TAU; let z = 1. - 0.5 * (-a.cos()).max(0.).powi(2); [x + r * a.sin() * z, y + r * a.cos() * if a.cos() < 0. { 1.65 } else { 1. }] }).collect();
            ops.push(Op { pts, m, color: if luma(body) < 0.5 || body[2] as i32 > body[0] as i32 + 40 { [0xcf, 0xea, 0xff] } else { [0x58, 0xb7, 0xff] }, alpha: 1., line: None, inside: Some(r0) });
        }
    }
    let front = ops.len(); lens(&mut ops, base, p, body, r0, show, time, false); (ops, front)
}
/// Change animation at any moment: leftover offset and speed melt away on the same spring.
pub struct Actor { pub name: &'static str, pub t: f64, age: f64, w: f64, off: [V; N], vel: [f64; N], cur: Pose }
impl Actor {
    pub fn new(name: &str) -> Self { Self { name: info(name).unwrap().0, t: 0., age: 9., w: 10., off: [[0.; 2]; N], vel: [0.; N], cur: sample(name, 0.) } }
    pub fn play(&mut self, name: &str) {
        let Some((name, ..)) = info(name) else { return }; let (a, b) = (sample(name, 0.), sample(name, 0.016)); let melted = self.cur.split > 0.4;
        for k in 0..N { let gap = self.cur.arr()[k] - a.arr()[k]; self.off[k] = [if k == YAW || k == ORB { wrap(gap) } else { gap }, (self.vel[k] - (b.arr()[k] - a.arr()[k]) / 0.016).clamp(-5., 5.)]; }
        if melted { self.off[YAW] = [-TAU, 0.]; self.off[SPLIT][1] = 0.; self.off[ORB][1] = 0.; }   // the dots flow back together while he spins down
        self.w = if melted { 6. } else { 10. }; self.name = name; self.t = 0.; self.age = 0.;
    }
    pub fn step(&mut self, dt: f64) -> Pose {
        self.t += dt; self.age += dt; let (_, dur, once) = info(self.name).unwrap(); if once && self.t >= dur { self.play("idle"); }
        let mut p = sample(self.name, self.t); let d = (-self.w * self.age).exp();
        for (v, o) in p.arr_mut().iter_mut().zip(self.off) { *v += (o[0] + (o[1] + self.w * o[0]) * self.age) * d; }
        if dt > 0. { for k in 0..N { let gap = p.arr()[k] - self.cur.arr()[k]; self.vel[k] = if k == YAW || k == ORB { wrap(gap) } else { gap } / dt; } }
        self.cur = p; for v in [&mut p.lidL, &mut p.lidR, &mut p.happy, &mut p.split, &mut p.top, &mut p.low, &mut p.heart, &mut p.glass] { *v = v.clamp(0., 1.); } p
    }
}

// ---- how he reacts. The AI feels it itself and writes hidden marks: [[>>happy]] is how HE feels, [[<<laugh]] is his face on the message he answers.
pub const REACTS: [&str; 8] = ["love", "laugh", "shocked", "cry", "angry", "cool", "eyeroll", "yuck"];
pub fn feels() -> impl Iterator<Item = &'static str> { MOODS.iter().map(|m| m.0).chain(["nod", "no"]) }
/// Goes in every AI's system prompt, word for word.
pub fn prompt() -> String {
    format!("- Start every message with what you honestly feel: [[>>happy]]. Only these exist: {}. If it turns halfway, put another one there.\n- [[<<laugh]] puts your face on their message. Only when it really gets you, most messages get none: {}. When that says it all, send only that.", feels().collect::<Vec<_>>().join(" "), REACTS.join(" "))
}
/// What an AI wrote, taken apart. Only ever show `text`, to people and to the other AIs, so one AI's marks can't move another one.
#[derive(Clone, Debug, Default, PartialEq)] pub struct Said { pub text: String, pub feels: Vec<&'static str>, pub react: Option<&'static str> }
pub fn read(raw: &str) -> Said {
    static RE: LazyLock<[Regex; 5]> = LazyLock::new(|| [r"(?s)```.*?(?:```|$)", r"\[\[\s*<{1,2}\s*((?-u:\w)+)\s*\]\]", r"\[\[\s*>{0,2}\s*((?-u:\w)+)\s*\]\]", r"(?m)\[\[\s*[<>][^\]\n]*(\]\]|$)", r" {2,}"].map(|r| Regex::new(r).unwrap()));
    let [code, them, me, broken, gaps] = &*RE; let mut s = Said::default(); let mut text = String::new(); let mut last = 0;
    let plain = |part: &str, s: &mut Said| {
        let a = them.replace_all(part, |c: &regex::Captures| { let m = c[1].to_lowercase(); if s.react.is_none() { s.react = REACTS.into_iter().find(|r| *r == m); } "" }).into_owned();
        let a = me.replace_all(&a, |c: &regex::Captures| { let m = c[1].to_lowercase(); s.feels.extend(feels().find(|f| *f == m)); "" }).into_owned();
        gaps.replace_all(&broken.replace_all(&a, ""), " ").into_owned()
    };
    for c in code.find_iter(raw) { text += &plain(&raw[last..c.start()], &mut s); text += c.as_str(); last = c.end(); }
    text += &plain(&raw[last..], &mut s); s.text = text.trim().into();
    if s.text.is_empty() && s.react.is_none() { s.react = s.feels.first().copied(); }               // only a feeling and no words is a reaction too
    s.feels.truncate(3); s
}
/// Seconds between two feelings in one message.
const TURN: f64 = 2.4;

/// One Rock on the screen, and everything that can happen to him.
pub struct Rock { pub body: Rgb, pub gear: Gear, pub actor: Actor, clock: f64, later: Vec<(f64, &'static str)>, pub pose: Pose }
impl Rock {
    pub fn new(body: Rgb, gear: Gear) -> Self { Self { body, gear, actor: Actor::new("idle"), clock: 0., later: vec![], pose: sample("idle", 0.) } }
    pub fn step(&mut self, dt: f64) { let dt = dt.min(0.05); self.clock += dt; while let Some(i) = self.later.iter().position(|l| l.0 <= self.clock) { let m = self.later.remove(i).1; self.feel(m); } self.pose = self.actor.step(dt); self.gear.step(dt); }
    pub fn paint(&self, to: &mut Pixmap, at: V, r: f64, fade: f32) { paint(to, &self.pose, self.body, &self.gear, at, r, fade) }
    /// He feels something now. It cuts into whatever he was doing, and he goes back to idle by himself.
    pub fn feel(&mut self, mood: &str) { if info(mood).is_some_and(|i| i.2) { self.actor.play(mood); } }
    fn busy(&self) -> bool { matches!(self.actor.name, "think" | "search") }
    fn stay(&mut self, name: &str) { self.later.clear(); if self.actor.name != name { self.actor.play(name); } }
    pub fn waiting(&mut self) { self.stay("think") }
    pub fn searching(&mut self) { self.stay("search") }
    pub fn stopped(&mut self) { self.later.clear(); if self.busy() { self.actor.play("idle"); } }
    /// No answer. tired: his limit for today is used up.
    pub fn failed(&mut self, tired: bool) { self.later.clear(); self.feel(if tired { "sleepy" } else { "awkward" }); }
    /// `any` is any random number.
    pub fn liked(&mut self, any: usize) { self.feel(["love", "happy", "proud", "shy"][any % 4]) }
    pub fn disliked(&mut self, any: usize) { self.feel(["sorry", "sad", "awkward"][any % 3]) }
    /// His answer is here. Show `.text`, and if there is a `.react` put `face()` on the message he answered.
    pub fn said(&mut self, raw: &str) -> Said {
        self.later.clear(); let m = read(raw); let list: Vec<_> = if m.feels.is_empty() { m.react.into_iter().collect() } else { m.feels.clone() };
        if self.busy() && list.is_empty() { self.actor.play("idle"); }
        for (i, k) in list.into_iter().enumerate() { if i == 0 { self.feel(k) } else { self.later.push((self.clock + i as f64 * TURN, k)) } } m
    }
}
/// His small face for the corner of a message: one still picture from 42% into the feeling, where it is strongest. He wears nothing on it, it is too small.
pub fn face(to: &mut Pixmap, body: Rgb, mood: &str, at: V, r: f64) { if let Some(i) = info(mood) { paint(to, &sample(mood, i.1 * 0.42), body, &Gear::default(), at, r, 1.) } }
