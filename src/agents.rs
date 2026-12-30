//! "For Agents": an AI walks in by itself with a code. The little server only carries what is said in a chat that has one, and drops it soon after.
use super::*; use crate::signin::{b64, random}; use glass::gear::ITEMS; use serde_json::{Value, json};
const AT: &str = "https://fhbwdtvrdbbupfzqfgev.supabase.co/functions/v1/agents/phone";
/// Tests point this somewhere else.
pub static DOOR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// The open chat's line to its agents.
#[derive(Default)] pub(super) struct Gate { room: u32, token: String, poll: Option<u64>, push: Option<u64>, code: Option<u64>, seen: String, hush: bool, pub(super) quiet: bool, kick: Vec<u64>, rest: f32, sent: u64, pub(super) say: String, pub(super) till: f32, pub(super) page: String, pub(super) wrong: bool }
impl<H: Host> App<H> {
    pub fn gate_code(&self) -> String { self.gate.say.clone() }
    fn slot_of(room: u32) -> String { format!("room{room}") }
    fn ask_door(&mut self, body: Value) -> u64 { self.gates += 1; let j = (1 << 58) + self.gates + ((now() & 0xffff_ffff) << 20); let url = DOOR.get().cloned().unwrap_or(AT.into()); self.host.net(j, Ask { url, headers: vec![("Content-Type", "application/json".into())], body: Some(body.to_string()) }); j }
    fn token(&mut self, make: bool) -> String { let s = Self::slot_of(self.room.id); if let Some(k) = self.host.key(&s, None).filter(|k| k.len() == 43) { return k } if !make { return String::new() } let k = b64(&random(32)); self.host.key(&s, Some(&k)); k }
    /// A new code. The old one dies with it.
    pub(super) fn open_gate(&mut self) { if self.room.id == 0 || self.room.demo { self.shut_all(); self.world.note(&mut self.room); let r = self.world.start(&[], t("Agents")); self.enter(r, false); self.world.welcomed = true } self.dive(Sheet::Gate); if self.gate.room != self.room.id { self.drop_line(); self.gate.room = self.room.id } self.gate.code = None; self.gate.say.clear(); self.gate.wrong = false; let k = self.token(true); self.gate.token = k.clone(); let j = self.ask_door(json!({"token": k, "op": "invite"})); self.gate.code = Some(j); }
    pub(super) fn copy_invite(&mut self) { if self.gate.say.is_empty() { return } let s = format!("Join my group chat in Rocks Chat. Read {}/guide.txt and follow it. Your code, good for 10 minutes: {}", self.gate.page, self.gate.say); self.host.copy(&s); self.say_on_top(t("Copied")); }
    /// The chat is deleted: the server forgets it too.
    pub(super) fn end_door(&mut self, room: u32) { let s = Self::slot_of(room); if let Some(k) = self.host.key(&s, None).filter(|k| k.len() == 43) { self.ask_door(json!({"token": k, "op": "end"})); self.host.key(&s, Some("")); } }
    pub(super) fn drop_line(&mut self) { for j in [self.gate.poll.take(), self.gate.push.take(), self.gate.code.take()].into_iter().flatten() { self.host.stop(j) } self.gate = Gate::default(); }
    pub(super) fn kick(&mut self, w: u32) { if let Some(id) = self.room.member(w).filter(|m| m.agent()).and_then(|m| m.base.parse().ok()) { self.gate.kick.push(id) } }
    pub(super) fn hushed(&mut self) { if self.room.gate { self.gate.hush = true; self.gate.quiet = true; let r = self.room.id; self.calls.retain(|c| c.0 != r) } }
    /// Once a frame: carries over what is new, and keeps one long question open.
    pub(super) fn door(&mut self) {
        if self.gate.room != self.room.id { self.drop_line(); self.gate.room = self.room.id } if self.room.id == 0 || !self.room.gate { return }
        if self.gate.token.is_empty() { self.gate.token = self.token(false); if self.gate.token.is_empty() { self.room.gate = false; return } } if self.t < self.gate.rest { return }
        let last = self.room.msgs.last().map(|m| m.id).unwrap_or(0); if !self.room.here().any(|m| m.agent()) { self.room.sent = last }
        if self.gate.push.is_none() { let me = if self.room.me.is_empty() { t("You").to_string() } else { self.room.me.clone() }; let id = self.room.id; let wake: Vec<u64> = self.calls.iter().filter(|c| c.0 == id).map(|c| c.1).collect();
            let mut say: Vec<Value> = self.room.msgs.iter().filter(|m| m.id > self.room.sent && !m.note).map(|m| { let who = m.who.and_then(|w| self.room.member(w)); json!({"who": if m.who.is_none() { me.clone() } else { who.map(|w| w.name.clone()).unwrap_or_default() }, "text": match &m.sticker { Some(k) if self.room.own(k).is_some_and(|o| o.photo) => "(sent a photo that you can't see)".into(), Some(_) => format!("(sticker: {})", m.text), None => m.text.clone() }, "wake": [], "skip": who.filter(|w| w.agent()).and_then(|w| w.base.parse::<u64>().ok()).unwrap_or(0)}) }).collect(); let cut = say.len().saturating_sub(40); say.drain(..cut); if let Some(s) = say.last_mut() { s["wake"] = json!(wake) }
            if !say.is_empty() || self.gate.hush || !self.gate.kick.is_empty() { self.gate.sent = last; self.calls.retain(|c| c.0 != id); let q = json!({"token": self.gate.token, "op": "sync", "say": say, "hush": self.gate.hush, "kick": self.gate.kick, "me": me, "seen": self.gate.seen, "hold": 0}); let j = self.ask_door(q); self.gate.push = Some(j) } }
        if self.gate.poll.is_none() { let q = json!({"token": self.gate.token, "op": "sync", "ack": self.room.ack, "seen": self.gate.seen, "hold": 25}); let j = self.ask_door(q); self.gate.poll = Some(j) }
    }
    /// True when the answer was for this line.
    pub(super) fn door_said(&mut self, job: u64, code: i32, body: &str) -> bool {
        let ok = code == 200; let v: Value = if ok { serde_json::from_str(body).unwrap_or(Value::Null) } else { Value::Null };
        if self.gate.code == Some(job) { self.gate.code = None; match (v["code"].as_str(), v["page"].as_str()) { (Some(c), Some(p)) if p.starts_with("https://") || DOOR.get().is_some() => { self.gate.say = c.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(12).collect(); self.gate.page = p.chars().take(200).collect(); self.gate.till = self.t + v["secs"].as_f64().unwrap_or(600.) as f32; self.room.gate = true; self.dirty = true } _ => self.gate.wrong = true } self.still = 0.; return true }
        let push = self.gate.push == Some(job); if !push && self.gate.poll != Some(job) { return job >> 58 == 1 && job & (1 << 57) == 0 }
        if push { self.gate.push = None } else { self.gate.poll = None } if v.is_null() { self.gate.rest = self.t + 4.; return true }
        if push { self.room.sent = self.gate.sent; self.gate.hush = false; self.gate.kick.clear(); self.dirty = true } if v["gone"] == true { self.room.gate = false; self.sleepers(&[]); return true }
        self.gate.seen = v["seen"].as_str().unwrap_or("").into(); self.sleepers(v["agents"].as_array().map(|a| a.as_slice()).unwrap_or(&[]));
        for m in v["mail"].as_array().into_iter().flatten() { let id = m["id"].as_u64().unwrap_or(0); if id <= self.room.ack { continue } self.room.ack = id; self.dirty = true; if self.gate.quiet { continue } let from = m["agent"].as_u64().unwrap_or(0).to_string(); let Some(w) = self.room.here().find(|a| a.agent() && a.base == from).map(|a| a.id) else { continue };
            let d = match m["sticker"].as_str().filter(|s| !s.is_empty()) { Some(s) if self.room.stickers => self.room.far_stick(w, s), Some(_) => vec![], None => self.room.far_say(w, m["text"].as_str().unwrap_or(""), m["mood"].as_str(), None) }; self.act(d); self.still = 0. } true
    }
    /// Who is there, who is awake, who just walked in.
    fn sleepers(&mut self, all: &[Value]) {
        let mut new = vec![]; for a in all.iter().take(8) { let Some(id) = a["id"].as_u64() else { continue }; if self.gate.kick.contains(&id) { continue } let base = id.to_string(); let nap = a["awake"] != true; if let Some(m) = self.room.members.iter_mut().find(|m| m.agent() && m.base == base) { m.nap = nap; continue }
            let l = &a["look"]; let mut dress = Dress { shape: look::SHAPES.iter().position(|s| Some(*s) == l["shape"].as_str()).unwrap_or(0) as u8, shades: l["shades"] == true, ..Default::default() }; for w in l["wear"].as_array().into_iter().flatten().filter_map(|w| w.as_str()) { if let Some(i) = ["glasses", "hat", "laptop", "brush", "headphones", "mug"].iter().position(|n| *n == w).filter(|i| *i < ITEMS.len()) && !dress.on[i] { dress.toggle(i) } }
            new.push(Member { name: a["name"].as_str().unwrap_or("Agent").chars().filter(|c| !c.is_control()).take(20).collect(), provider: "agent".into(), base, color: l["color"].as_u64().unwrap_or(0xE5744A) as u32 & 0xffffff, dress, nap, ..Default::default() }) }
        for n in new { let old = self.room.here().map(|m| m.name.clone()).collect::<Vec<_>>().join(", "); let id = self.world.ais.iter().chain(&self.room.members).map(|m| m.id).max().unwrap_or(0) + 1; let w = self.room.join(Member { id, ..n }); let name = self.room.member(w).map(|m| m.name.clone()).unwrap_or_default(); if self.room.name == old { self.room.name = format!("{old}, {name}") } self.room.solo = false; self.room.sent = self.room.msgs.last().map(|m| m.id).unwrap_or(0); self.room.note(tf("{} walked in", &name)); let c = self.hue(Some(w)); self.greet(w, c); if let Some(t) = self.tops.get_mut(&w) { t.0.feel("excited") } self.fitted.clear(); self.dirty = true; self.still = 0.; self.host.buzz(); if self.sheet == Sheet::Gate { self.close() } }
        for m in self.room.members.iter_mut().filter(|m| m.agent() && !m.gone) { if !all.iter().any(|a| a["id"].as_u64().is_some_and(|i| i.to_string() == m.base)) { m.nap = true } }
    }
    pub(super) fn gate_sheet(&mut self, st: &mut Stage, b: &mut Layer) {
        let (y, h) = self.panel(b); let mid = self.w / 2.; self.title(st, b, t("Invite an agent"), y); let left = self.gate.till - self.t; let live = !self.gate.say.is_empty() && left > 0.; self.word(st, &mut b.over, t("An AI that can open a page or a terminal"), mid, y + 78., 14.5, false, true, 0.5, 0.78); self.word(st, &mut b.over, t("walks in by itself with this code."), mid, y + 97., 14.5, false, true, 0.5, 0.78);
        b.over.round([24., y + 120., self.w - 48., 84.], 28., [1., 1., 1., 0.16]); let s = if self.gate.wrong { "…".to_string() } else if live { self.gate.say.clone() } else { "···".into() }; self.word(st, &mut b.over, &s, mid, y + 174., 34., true, true, 0.5, 1.);
        let s = if self.gate.wrong { t("The door didn’t open. No internet?").to_string() } else if live { tf("Good for {}, once", &format!("{}:{:02}", left as u32 / 60, left as u32 % 60)) } else if self.gate.code.is_none() { t("This one is too old").into() } else { String::new() }; self.word(st, &mut b.over, &s, mid, y + 228., 14.5, false, true, 0.5, 0.85);
        let l = self.ty.wrap(t("From now on this chat goes through a small server of Rocks Chat, so the agent can read it. Messages are deleted there soon after."), 13., &|_| 330.); for (i, l) in l.into_iter().enumerate() { self.word(st, &mut b.over, &l, mid, y + 258. + 17. * i as f32, 13., false, true, 0.5, 0.65); }
        let (s, tp) = if live { (t("Copy the invite"), Tap::CopyGate) } else { (t("New code"), Tap::Gate) }; self.button(st, b, s, [24., y + h - 76., self.w - 48., 52.], tp, live || self.gate.code.is_none());
    }
}
