//! Rocks are painted by two hands of their own, so a frame never waits for one. Only the newest look of each counts.
use glass::rock::Rock; use resvg::tiny_skia::Pixmap; use std::{collections::HashMap, sync::{Arc, Condvar, Mutex, mpsc::*}};
pub struct Job { pub rock: Rock, pub n: u32, pub px: f32, pub turn: u64 }
pub struct Done { pub key: u64, pub n: u32, pub px: f32, pub turn: u64, pub data: Vec<u8> }
type Desk = Arc<(Mutex<(HashMap<u64, Job>, bool)>, Condvar)>;
pub struct Painter { desk: Desk, rx: Receiver<Done>, turn: u64, pub open: usize }
pub fn paint(j: &Job) -> Vec<u8> { let mut m = Pixmap::new(j.n, j.n).unwrap(); let h = j.n as f64 / 2.; j.rock.paint(&mut m, [h, h], j.px as f64, 1.); m.take() }
impl Default for Painter { fn default() -> Self { Self::new() } }
impl Painter {
    pub fn new() -> Self { let desk: Desk = Default::default(); let (tx, rx) = channel(); for i in 0..2 { let (d, tx) = (desk.clone(), tx.clone()); std::thread::Builder::new().name(format!("rocks{i}")).stack_size(4 << 20).spawn(move || loop {
        let (key, job) = { let mut g = d.0.lock().unwrap(); loop { if g.1 { return } if let Some(k) = g.0.iter().min_by_key(|j| j.1.turn).map(|j| *j.0) { let j = g.0.remove(&k).unwrap(); break (k, j) } g = d.1.wait(g).unwrap() } };
        if tx.send(Done { key, n: job.n, px: job.px, turn: job.turn, data: paint(&job) }).is_err() { return } }).unwrap(); } Self { desk, rx, turn: 0, open: 0 } }
    pub fn ask(&mut self, key: u64, rock: Rock, n: u32, px: f32) { self.turn += 1; let j = Job { rock, n, px, turn: self.turn }; let mut g = self.desk.0.lock().unwrap(); if let Some(old) = g.0.get_mut(&key) { let t = old.turn; *old = Job { turn: t.max(j.turn), ..j } } else { g.0.insert(key, j); self.open += 1; } drop(g); self.desk.1.notify_one(); }
    pub fn take(&mut self, wait: bool) -> Option<Done> { if self.open == 0 { return None } let d = if wait { self.rx.recv().ok() } else { self.rx.try_recv().ok() }; if d.is_some() { self.open -= 1 } d }
}
impl Drop for Painter { fn drop(&mut self) { self.desk.0.lock().unwrap().1 = true; self.desk.1.notify_all() } }
/// Where the time of a frame goes. Long press the version number to see it.
#[derive(Default, Clone)] pub struct Meter { pub on: bool, pub part: [f32; 5], pub worst: [f32; 5], pub frame: f32, pub high: f32, pub late: u32, pub all: u32, last: Option<std::time::Instant>, pub gpu: String }
pub const PARTS: [&str; 5] = ["words", "Rocks", "chat", "glass", "screen"];
impl Meter {
    pub fn time<T>(&mut self, i: usize, f: impl FnOnce() -> T) -> T { let t = std::time::Instant::now(); let r = f(); self.add(i, t); r }
    pub fn add(&mut self, i: usize, t: std::time::Instant) { let ms = t.elapsed().as_secs_f32() * 1000.; self.part[i] += ms }
    pub fn turn(&mut self) { let now = std::time::Instant::now(); if let Some(l) = self.last { let ms = (now - l).as_secs_f32() * 1000.; if ms < 200. { self.frame += (ms - self.frame) * 0.05; self.high = (self.high * 0.995).max(ms); self.all += 1; if ms > 18.5 { self.late += 1 } } } self.last = Some(now); for i in 0..5 { self.worst[i] = (self.worst[i] * 0.997).max(self.part[i]); self.part[i] = 0. } }
    pub fn say(&self) -> String { let top = (0..5).max_by(|a, b| self.worst[*a].total_cmp(&self.worst[*b])).unwrap(); format!("Rocks Chat {}\n{}\nframe {:.1} ms, worst {:.1} ms\nlate {} of {}\ncostliest: {}\n{}", env!("CARGO_PKG_VERSION"), self.gpu, self.frame, self.high, self.late, self.all, PARTS[top], (0..5).map(|i| format!("{} {:.1}", PARTS[i], self.worst[i])).collect::<Vec<_>>().join(", ")) }
}
