//! Stickers are drawn on a thread of their own, twelve pictures a second, and only the last few stay in memory.
use crate::{look::{Dress, Movie}, own, sticker};
use glass::gear::hex;
use std::{collections::{HashMap, VecDeque}, hash::{Hash, Hasher}, sync::{Arc, Condvar, Mutex}};
pub const FPS: f64 = 12.;
#[derive(Clone)] struct Job { key: u64, i: usize, id: &'static str, t: f64, color: u32, dress: Dress, n: u32 }
#[derive(Default)] struct Desk { todo: VecDeque<Job>, done: Vec<(u64, usize, Vec<u8>)>, busy: bool }
struct Set { best: Option<Vec<u8>>, frames: Vec<Option<Vec<u8>>>, asked: bool, used: u64 }
/// Which kind of file it is.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Film { Face, Sticker, Photo }
pub struct Player { reel: std::sync::mpsc::Sender<(String, Film, Vec<u8>)>, back: std::sync::mpsc::Receiver<(String, Option<Movie>)>, films: HashMap<String, (Option<Movie>, bool, u64)>, desk: Arc<(Mutex<Desk>, Condvar)>, sets: HashMap<u64, Set>, now: u64 }
impl Default for Player { fn default() -> Self { Self::new() } }
impl Player {
    pub fn new() -> Self {
        let desk: Arc<(Mutex<Desk>, Condvar)> = Default::default(); let d = desk.clone();
        std::thread::Builder::new().name("stickers".into()).stack_size(8 << 20).spawn(move || loop { let j = { let mut g = d.0.lock().unwrap(); g.busy = false; d.1.notify_all(); loop { if Arc::strong_count(&d) == 1 { return } if let Some(j) = g.todo.pop_front() { g.busy = true; break j } g = d.1.wait_timeout(g, std::time::Duration::from_secs(1)).unwrap().0; } }; let p = sticker::draw(j.id, j.t, hex(j.color), &j.dress.gear(), j.n); d.0.lock().unwrap().done.push((j.key, j.i, p.take())); }).unwrap();
        let (reel, rx) = std::sync::mpsc::channel::<(String, Film, Vec<u8>)>(); let (tx, back) = std::sync::mpsc::channel(); std::thread::Builder::new().name("films".into()).spawn(move || for (n, k, b) in rx { let m = match k { Film::Face => Movie::read(&b, 192), Film::Sticker => own::movie(&b), Film::Photo => own::still(&b) }; if tx.send((n, m)).is_err() { return } }).unwrap();
        Self { reel, back, films: HashMap::new(), desk, sets: HashMap::new(), now: 0 }
    }
    pub fn key(id: &str, color: u32, dress: &Dress, n: u32) -> u64 { let mut h = std::hash::DefaultHasher::new(); (id, crate::lang::pt(), color, dress.on, &dress.dyes, dress.shape, dress.logos, dress.shades, dress.shine, n).hash(&mut h); h.finish() }
    /// A film from a file, read on the other thread. `open` is only called the first time. Some(None): it is broken.
    pub fn film(&mut self, name: &str, kind: Film, open: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> Option<Option<&Movie>> { let now = self.now; if !self.films.contains_key(name) { let b = open(name); let bad = b.is_none(); if let Some(b) = b { let _ = self.reel.send((name.into(), kind, b)); } self.films.insert(name.into(), (None, bad, now)); } let f = self.films.get_mut(name).unwrap(); f.2 = now; if f.1 { Some(f.0.as_ref()) } else { None } }
    pub fn drop_film(&mut self, name: &str) { self.films.remove(name); }
    /// Once per screen frame.
    pub fn tick(&mut self) { self.now += 1; while let Ok((n, m)) = self.back.try_recv() { if let Some(f) = self.films.get_mut(&n) { f.0 = m; f.1 = true } }
        // the memory they take, oldest look first
        let size = |f: &(Option<Movie>, bool, u64)| f.0.as_ref().map(|m| m.frames.len() * m.frames[0].1.len()).unwrap_or(0); let mut all: usize = self.films.values().map(size).sum(); while all > 90 << 20 { let Some(k) = self.films.iter().filter(|f| f.1.1 && f.1.2 + 30 < self.now).min_by_key(|f| f.1.2).map(|f| f.0.clone()) else { break }; all -= size(&self.films[&k]); self.films.remove(&k); } let done = std::mem::take(&mut self.desk.0.lock().unwrap().done); for (k, i, px) in done { if let Some(s) = self.sets.get_mut(&k) { if i == usize::MAX { s.best = Some(px) } else { s.frames[i] = Some(px) } } }
        // four moving ones at most, and stills that nobody looks at go too
        let mut full: Vec<(u64, u64)> = self.sets.iter().filter(|s| s.1.asked).map(|s| (s.1.used, *s.0)).collect(); full.sort(); while full.len() > 4 { let k = full.remove(0).1; let s = self.sets.get_mut(&k).unwrap(); s.asked = false; for f in &mut s.frames { *f = None } self.desk.0.lock().unwrap().todo.retain(|j| j.key != k || j.i == usize::MAX); }
        if self.sets.len() > 48 { let mut v: Vec<(u64, u64)> = self.sets.iter().map(|s| (s.1.used, *s.0)).collect(); v.sort(); for (u, k) in v.into_iter().take(12) { if u + 60 < self.now { self.sets.remove(&k); } } } }
    /// The picture for this moment. `t` None: the still one. The number says which picture it is.
    pub fn get(&mut self, id: &'static str, color: u32, dress: &Dress, n: u32, t: Option<f64>) -> Option<(u64, usize, &[u8])> {
        let key = Self::key(id, color, dress, n); let k = sticker::find(id)?; let count = (k.len * FPS).round() as usize; let job = |i: usize, t: f64| Job { key, i, id, t, color, dress: dress.clone(), n };
        let mut new = vec![]; let s = self.sets.entry(key).or_insert_with(|| { new.push(job(usize::MAX, k.best)); Set { best: None, frames: vec![None; count], asked: false, used: 0 } }); s.used = self.now; if !new.is_empty() { let mut g = self.desk.0.lock().unwrap(); g.todo.push_front(new.pop().unwrap()); self.desk.1.notify_all(); }
        if t.is_some() && !s.asked { s.asked = true; let mut g = self.desk.0.lock().unwrap(); g.todo.extend((0..count).map(|i| job(i, i as f64 / count as f64 * k.len))); self.desk.1.notify_all(); }
        if let Some(t) = t && s.frames.iter().all(|f| f.is_some()) { let i = (t.rem_euclid(k.len) / k.len * count as f64) as usize % count; return Some((key, i, s.frames[i].as_ref().unwrap())) } s.best.as_ref().map(|b| (key, usize::MAX, &b[..]))
    }
    /// Is it ready to move?
    pub fn ready(&self, id: &str, color: u32, dress: &Dress, n: u32) -> bool { self.sets.get(&Self::key(id, color, dress, n)).is_some_and(|s| s.frames.iter().all(|f| f.is_some())) }
    /// For films and tests: wait until everything asked for is drawn.
    pub fn finish(&mut self) { { let mut g = self.desk.0.lock().unwrap(); while g.busy || !g.todo.is_empty() { g = self.desk.1.wait_timeout(g, std::time::Duration::from_millis(50)).unwrap().0 } } while self.films.values().any(|f| !f.1) { std::thread::sleep(std::time::Duration::from_millis(5)); self.tick() } self.tick() }
}
