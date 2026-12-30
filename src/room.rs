//! The room: who is in it, what was said, whose turn it is. No screen and no phone in here, so all of it can be tested.
use crate::{ai::{self, Ask, Bit}, look::Dress, own::{self, Own}, sticker};
use glass::rock::{self, read};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)] #[serde(default)] pub struct Member { pub id: u32, pub name: String, pub provider: String, pub base: String, pub model: String, pub color: u32, pub read: u64, pub wrote: u64, pub left: Option<f32>, pub gone: bool, /// What the person dressed him in.
    pub dress: Dress, /// What the person wants him for, in their words.
    pub purpose: String, /// A picture instead of his Rock.
    pub pfp: String, /// Used up: he lies dead until `back` (seconds since 1970, 0 if nobody said when), or until there is credit again.
    pub out: bool, pub broke: bool, pub back: u64, /// This model can't look at pictures.
    pub blind: bool, /// Quiet in this chat: answers only when somebody calls him.
    #[serde(skip)] pub mute: bool, /// A made-up one, for the chat that shows how it works.
    pub demo: bool, /// Talks through the person's own ChatGPT plan.
    pub plan: bool, /// An agent that stopped waiting for messages.
    #[serde(skip)] pub nap: bool, /// How often an agent has changed its own name or look on its page.
    pub rev: u64 }
#[derive(Clone, Debug, Serialize, Deserialize, Default)] #[serde(default)] pub struct Msg { pub id: u64, /// None: the person.
    pub who: Option<u32>, pub text: String, /// What he felt when he sent it.
    pub mood: Option<String>, pub reply: Option<u64>, /// Rock faces put on it by AIs.
    pub faces: Vec<(u32, String)>, /// The person's own emoji on it.
    pub emoji: Option<String>, pub read: u64, pub wrote: u64, /// A line from the app itself, never sent to an AI.
    pub note: bool, /// A sticker instead of a bubble. `text` holds its words.
    pub sticker: Option<String>, /// Who plays in it. None: the one who sent it.
    pub cast: Option<u32>, /// When, in seconds since 1970. 0 for messages from before that was kept.
    pub at: u64 }
/// An AI's place in one chat.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default)] #[serde(default)] pub struct Seat { pub id: u32, pub gone: bool, pub mute: bool }
#[derive(Clone, Debug, Serialize, Deserialize)] #[serde(default)] pub struct Room { /// 0 is the lobby behind the home screen, where every AI sits.
    pub id: u32, pub solo: bool, pub pin: bool, pub mute: bool, pub archived: bool, pub demo: bool, pub unread: u32, pub seats: Vec<Seat>, /// The last message, for the home screen.
    pub last: Option<Msg>, /// May they call each other, and send stickers?
    pub calls: bool, pub stickers: bool, #[serde(skip)] pub loaded: bool, #[serde(skip)] pub now: u64,
    pub name: String, #[serde(skip_serializing)] pub me: String, pub wall: String, pub glass: bool, #[serde(skip_serializing)] pub members: Vec<Member>, #[serde(skip_serializing)] pub msgs: Vec<Msg>, #[serde(skip_serializing)] pub next: u64, /// His own photo as wallpaper.
    pub photo: String, /// The person's bubble color, None follows the wallpaper.
    #[serde(skip_serializing)] pub mine: Option<u32>, /// What the person's own Rock wears, for stickers.
    #[serde(skip_serializing)] pub dress: Dress, /// Stickers and photos of the person's own.
    #[serde(skip_serializing)] pub own: Vec<Own>, /// Which message used a sticker last, for the order in the drawer.
    #[serde(skip_serializing)] pub used: std::collections::BTreeMap<String, u64>, #[serde(skip)] pub jobs: Vec<Job>, /// AI calls AI, in a row.
    #[serde(skip)] pub pings: u32, /// No end to it: they may call each other as long as they like. "Shut up" still stops everyone.
    pub free: bool, #[serde(skip)] pub hushed: bool, /// Agents can walk in here. The last message they got, and the last one that came from them.
    pub gate: bool, pub sent: u64, pub ack: u64 }
impl Default for Room { fn default() -> Self { Self { id: 0, solo: false, pin: false, mute: false, archived: false, demo: false, unread: 0, seats: vec![], last: None, calls: true, stickers: true, loaded: false, now: 0, name: "Group chat".into(), me: "Me".into(), wall: "clouds".into(), glass: false, members: vec![], msgs: vec![], next: 1, photo: String::new(), mine: None, dress: Dress::default(), own: vec![], used: Default::default(), jobs: vec![], pings: 0, free: false, hushed: false, gate: false, sent: 0, ack: 0 } } }
/// One AI answering right now.
#[derive(Clone, Debug, Default)] pub struct Job { pub id: u64, pub who: u32, tail: String, fence: bool, answers: Option<u64>, calls: Vec<u32>, said: Vec<u64>, stuck: bool, /// Pictures he was shown with this question.
    pub shown: Vec<u32>, pub tries: u8, read: u64, wrote: u64, /// Somebody called him while he was busy.
    pub again: bool }
#[derive(Clone, Debug, PartialEq)] pub enum Do { /// Send this member's question.
    Wake { job: u64, who: u32 }, Stop { job: u64 }, /// A new bubble, with what he feels in it.
    Said { msg: u64, who: Option<u32>, raw: String }, Face { msg: u64, who: u32, mood: String }, Feel { who: u32, raw: String }, Done { who: u32 }, Failed { who: u32, tired: bool }, /// A short limit: the same question again in a moment.
    Later { job: u64, who: u32, secs: f32 }, Died { who: u32 }, Rose { who: u32 }, /// An agent far away has to hear this. Everyone has to be quiet.
    Call { who: u32 }, Hush }
/// Three calls in a row between AIs, then the person has to say something.
pub const PINGS: u32 = 3;

fn plain(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ã' | 'â' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', c if c.is_alphanumeric() || c == '@' => c, _ => ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ") }
pub fn shut_up(s: &str) -> bool { let p = plain(s); let p = format!(" {p} "); [" shut up ", " stfu ", " cala a boca ", " calem a boca ", " cala boca ", " calaboca ", " calem se ", " fiquem quietos "].iter().any(|w| p.contains(w)) || ["stop", "quiet", "be quiet", "shush", "silence", "enough", "para", "parem", "quieto", "quietos", "silencio", "chega", "stop it"].contains(&p.trim()) }
impl Member { /// From his computer. He reads and talks by himself, nobody here can wake him.
    pub fn far(&self) -> bool { self.provider == "mcp" || self.agent() }
    /// Walked in by itself through the page for agents. Can be called while it waits.
    pub fn agent(&self) -> bool { self.provider == "agent" } }
impl Room {
    pub fn rock(&self) -> u32 { self.mine.unwrap_or(0x9a9aa8) }
    pub fn member(&self, id: u32) -> Option<&Member> { self.members.iter().find(|m| m.id == id) }
    pub fn here(&self) -> impl Iterator<Item = &Member> { self.members.iter().filter(|m| !m.gone) }
    pub fn msg(&self, id: u64) -> Option<&Msg> { self.msgs.iter().rev().find(|m| m.id == id) }
    pub fn busy(&self, who: u32) -> bool { self.jobs.iter().any(|j| j.who == who) }
    fn id(&mut self) -> u64 { self.next += 1; self.next }
    pub fn join(&mut self, mut m: Member) -> u32 { if m.id == 0 { m.id = self.members.iter().map(|m| m.id).max().unwrap_or(0) + 1 } let base = m.name.clone(); let mut n = 2; while self.here().any(|o| plain(&o.name) == plain(&m.name)) { m.name = format!("{base} {n}"); n += 1 } let id = m.id; self.members.push(m); id }
    pub fn leave(&mut self, who: u32) -> Vec<Do> { if let Some(m) = self.members.iter_mut().find(|m| m.id == who) { m.gone = true } let out = self.jobs.iter().filter(|j| j.who == who).map(|j| Do::Stop { job: j.id }).collect(); self.jobs.retain(|j| j.who != who); out }
    fn push(&mut self, who: Option<u32>, text: String) -> u64 { let id = self.id(); self.msgs.push(Msg { id, who, text, at: self.now, ..Default::default() }); id }
    pub fn note(&mut self, text: String) -> u64 { let id = self.push(None, text); self.msgs.last_mut().unwrap().note = true; id }
    /// Who is meant: every @name, or else every name said as a word.
    pub fn named(&self, text: &str, not: Option<u32>) -> Vec<u32> {
        let p = format!(" {} ", plain(text).replace('@', " @")); let p = p.split_whitespace().collect::<Vec<_>>().join(" "); let p = format!(" {p} "); let all: Vec<(u32, String)> = self.here().filter(|m| Some(m.id) != not).map(|m| (m.id, plain(&m.name))).collect();
        if p.contains(" @everyone ") || p.contains(" @all ") || p.contains(" @todos ") { return all.into_iter().map(|a| a.0).collect() }
        let at: Vec<u32> = all.iter().filter(|a| p.contains(&format!(" @{} ", a.1)) || p.contains(&format!(" @{} ", a.1.replace(' ', "")))).map(|a| a.0).collect(); if !at.is_empty() || not.is_some() { return at }
        all.into_iter().filter(|a| p.contains(&format!(" {} ", a.1))).map(|a| a.0).collect()
    }
    fn wake(&mut self, who: u32, answers: Option<u64>) -> Option<Do> { if self.member(who).is_some_and(|m| m.agent() && !m.gone) { return Some(Do::Call { who }) } if self.member(who).is_none_or(|m| m.far() || m.out || m.gone) { return None } if let Some(j) = self.jobs.iter_mut().find(|j| j.who == who) { j.again = true; return None } let id = self.id(); self.jobs.push(Job { id, who, answers, ..Default::default() }); Some(Do::Wake { job: id, who }) }
    /// The person says something. Whoever is named answers, or everyone if nobody is.
    pub fn say(&mut self, text: &str, reply: Option<u64>) -> Vec<Do> {
        let text = text.trim(); if text.is_empty() { return vec![] } self.pings = 0; self.hushed = false; let id = self.push(None, text.into()); self.msgs.last_mut().unwrap().reply = reply; let mut out = vec![Do::Said { msg: id, who: None, raw: text.into() }];
        if shut_up(text) { out.extend(self.hush()); return out }
        let mut who = self.named(text, None); if who.is_empty() && let Some(w) = reply.and_then(|r| self.msg(r)).and_then(|m| m.who).filter(|w| self.member(*w).is_some_and(|m| !m.gone)) { who = vec![w] } if who.is_empty() { who = self.here().filter(|m| !m.mute).map(|m| m.id).collect() }
        for w in who { out.extend(self.wake(w, Some(id))) } out
    }
    /// The person sends a sticker. Whoever plays in it answers, or everyone.
    pub fn stick(&mut self, id: &str, cast: Option<u32>, reply: Option<u64>) -> Vec<Do> {
        let Some(words) = self.words_of(id) else { return vec![] }; self.pings = 0; self.hushed = false; let n = self.push(None, words); self.used.insert(id.into(), n); { let m = self.msgs.last_mut().unwrap(); (m.sticker, m.cast, m.reply) = (Some(id.into()), cast, reply); } let mut out = vec![Do::Said { msg: n, who: None, raw: String::new() }];
        let one = reply.and_then(|r| self.msg(r)).and_then(|m| m.who).or(cast).filter(|w| self.member(*w).is_some_and(|m| !m.gone)); let who: Vec<u32> = one.map(|w| vec![w]).unwrap_or_else(|| self.here().filter(|m| !m.mute).map(|m| m.id).collect()); for w in who { out.extend(self.wake(w, Some(n))) } out
    }
    /// Is it the person's turn to say something?
    fn enough(&self) -> bool { self.hushed || !self.calls || !self.free && self.pings >= PINGS }
    /// Everyone stops, right now.
    pub fn hush(&mut self) -> Vec<Do> { self.pings = PINGS; self.hushed = true; let out = self.jobs.iter().flat_map(|j| [Do::Stop { job: j.id }, Do::Done { who: j.who }]).chain([Do::Hush]).collect(); self.jobs.clear(); out }
    /// The provider said no. Only its own words decide if he is dead or just has to wait.
    pub fn stopped(&mut self, job: u64, why: ai::Stop, now: u64) -> Vec<Do> {
        let Some(n) = self.jobs.iter().position(|j| j.id == job) else { return vec![] }; let who = self.jobs[n].who; let (back, broke) = match why { ai::Stop::Wait(secs) if self.jobs[n].tries < 3 => { self.jobs[n].tries += 1; return vec![Do::Later { job, who, secs: secs * [1., 1.5, 2.][self.jobs[n].tries as usize - 1] }] } ai::Stop::Wait(_) => return self.hear(job, Bit::Bad("Too busy right now, try again in a minute".into())), ai::Stop::Other(s) => return self.hear(job, Bit::Bad(s)), ai::Stop::Out(s) => (s.map(|s| now + s).unwrap_or(0), false), ai::Stop::Broke => (0, true) };
        self.jobs.remove(n); if let Some(m) = self.members.iter_mut().find(|m| m.id == who) { (m.out, m.broke, m.back) = (true, broke, back) } let id = self.push(Some(who), "Daily Limit!".into()); self.msgs.last_mut().unwrap().sticker = Some("limit".into()); vec![Do::Said { msg: id, who: Some(who), raw: String::new() }, Do::Died { who }]
    }
    /// Whoever's time has come gets up. `who` gets up now, because the person wants to try.
    pub fn rise(&mut self, now: u64, who: Option<u32>) -> Vec<Do> { let mut o = vec![]; for m in self.members.iter_mut().filter(|m| m.out && (Some(m.id) == who || m.back > 0 && m.back <= now)) { (m.out, m.broke, m.back) = (false, false, 0); o.push(Do::Rose { who: m.id }) } o }
    pub fn emoji(&mut self, msg: u64, e: &str) { if let Some(m) = self.msgs.iter_mut().find(|m| m.id == msg) { m.emoji = if m.emoji.as_deref() == Some(e) { None } else { Some(e.into()) } } }
    /// Words coming in. Every finished line is a bubble of its own, sent while he is still going.
    pub fn hear(&mut self, job: u64, bit: Bit) -> Vec<Do> {
        let Some(n) = self.jobs.iter().position(|j| j.id == job) else { return vec![] };
        match bit {
            Bit::Words(w) => { let mut out = vec![]; for c in w.chars() { let j = &mut self.jobs[n]; if c != '\n' { j.tail.push(c); continue }
                    if j.tail.rsplit('\n').next().unwrap_or("").trim_start().starts_with("```") { j.fence = !j.fence; }
                    if j.fence { j.tail.push('\n'); continue } let t = std::mem::take(&mut j.tail); out.extend(self.thought(n, &t)); } out }
            Bit::Used { read, wrote } => { let j = &mut self.jobs[n]; if let Some(r) = read { j.read = r } if let Some(w) = wrote { j.wrote = w } vec![] }
            Bit::Bad(why) => { let j = self.jobs.remove(n); let name = self.member(j.who).map(|m| m.name.clone()).unwrap_or_default(); let tired = why.to_lowercase().contains("used up"); let why = crate::lang::any(&why); let id = self.note(format!("{name}: {why}")); vec![Do::Stop { job }, Do::Failed { who: j.who, tired }, Do::Said { msg: id, who: None, raw: String::new() }] }
            Bit::End => { let t = std::mem::take(&mut self.jobs[n].tail); let mut out = self.thought(n, &t); let j = self.jobs.remove(n); let k = j.said.len() as u64; for id in &j.shown { if let Some(o) = self.own.iter_mut().find(|o| o.id == *id) { o.notes.entry(j.who).or_default(); } }
                for (i, id) in j.said.iter().enumerate() { if let Some(m) = self.msgs.iter_mut().find(|m| m.id == *id) { if i == 0 { m.read = j.read } m.wrote = j.wrote / k + if (i as u64) < j.wrote % k { 1 } else { 0 } } }
                if let Some(m) = self.members.iter_mut().find(|m| m.id == j.who) { m.read += j.read; m.wrote += j.wrote } out.push(Do::Done { who: j.who });
                let last = self.msgs.last().map(|m| m.id); for w in j.calls { if self.enough() { break } if self.member(w).is_some_and(|m| (!m.far() || m.agent()) && !m.out) { self.pings += 1; out.extend(self.wake(w, last)) } }
                if j.again && self.msgs.last().is_some_and(|m| m.who != Some(j.who)) { out.extend(self.wake(j.who, last)) } out }
        }
    }
    /// Somebody on the computer says something. He is not called, so there is no job behind it.
    /// The one the person added, from the name a message keeps: "own:3".
    pub fn own(&self, key: &str) -> Option<&Own> { let n: u32 = key.strip_prefix("own:")?.parse().ok()?; self.own.iter().find(|o| o.id == n) }
    pub fn words_of(&self, key: &str) -> Option<String> { sticker::find(key).map(|k| k.words.to_string()).or_else(|| self.own(key).map(|o| o.name.clone())) }
    /// A name an AI wrote, to the sticker it means.
    pub fn key_of(&self, name: &str) -> Option<String> { let p = plain(name); sticker::find(name.trim()).map(|k| k.id.to_string()).or_else(|| self.own.iter().find(|o| !o.gone && !o.just_me && !o.photo && plain(&o.name) == p).map(|o| format!("own:{}", o.id))) }
    /// Everything in the drawer, last used first.
    pub fn drawer(&self) -> Vec<String> { let mut v: Vec<String> = self.own.iter().rev().filter(|o| !o.gone && !o.photo).map(|o| format!("own:{}", o.id)).chain(sticker::ALL.iter().map(|k| k.id.to_string())).collect(); v.sort_by_key(|k| std::cmp::Reverse(self.used.get(k).copied().unwrap_or(0))); v }
    pub fn add(&mut self, mut o: Own) -> u32 { o.id = self.own.iter().map(|o| o.id).max().unwrap_or(0) + 1; o.name = own::tidy(&o.name, 24); if o.name.is_empty() { o.name = "Sticker".into() } o.when = own::tidy(&o.when, 80); let base = o.name.clone(); let mut n = 2; while !o.photo && self.key_of(&o.name).is_some() { o.name = format!("{base} {n}"); n += 1 } let id = o.id; self.own.push(o); id }
    /// A photo in the chat, seen by whoever answers.
    pub fn photo(&mut self, file: String, w: u32, h: u32, reply: Option<u64>) -> Vec<Do> { let id = self.add(Own { name: "Photo".into(), file, photo: true, gone: true, w, h, ..Default::default() }); self.stick(&format!("own:{id}"), None, reply) }
    /// Files that no drawer and no message needs any more.
    pub fn sweep(&mut self) -> Vec<String> { let used: Vec<u32> = self.msgs.iter().filter_map(|m| m.sticker.as_ref()?.strip_prefix("own:")?.parse().ok()).collect(); let (keep, drop): (Vec<Own>, Vec<Own>) = std::mem::take(&mut self.own).into_iter().partition(|o| !o.gone || used.contains(&o.id)); self.own = keep; drop.into_iter().map(|o| o.file).collect() }
    /// Pictures in the last few messages that this one never saw. Two at most, so it stays cheap.
    pub fn unseen(&self, who: u32) -> Vec<&Own> { if self.member(who).is_none_or(|m| m.blind) { return vec![] } let mut v: Vec<&Own> = vec![]; for m in self.msgs.iter().rev().take(24) { if let Some(o) = m.sticker.as_ref().and_then(|k| self.own(k)) && !o.notes.contains_key(&who) && !v.iter().any(|x| x.id == o.id) { v.push(o) } if v.len() == 2 { break } } v }
    pub fn far_say(&mut self, who: u32, text: &str, mood: Option<&str>, reply: Option<u64>) -> Vec<Do> {
        let mood = mood.filter(|m| rock::feels().any(|f| f == *m)); let clean = read(text).text; if clean.is_empty() || self.member(who).is_none_or(|m| m.gone) { return vec![] } let mut out = vec![];
        for l in split(&clean) { let calls = self.named(&l, Some(who)); let raw = format!("{}{l}", mood.map(|m| format!("[[>>{m}]]")).unwrap_or_default()); let id = self.push(Some(who), l); { let m = self.msgs.last_mut().unwrap(); m.mood = mood.map(|m| m.into()); m.reply = reply.filter(|r| *r != id); } out.push(Do::Said { msg: id, who: Some(who), raw }); for w in calls { if self.enough() { break } if let Some(d) = self.wake(w, Some(id)) { self.pings += 1; out.push(d) } } } out
    }
    pub fn far_stick(&mut self, who: u32, id: &str) -> Vec<Do> { let Some(k) = self.key_of(id) else { return vec![] }; let words = self.words_of(&k).unwrap_or_default(); let n = self.push(Some(who), words); self.used.insert(k.clone(), n); self.msgs.last_mut().unwrap().sticker = Some(k); vec![Do::Said { msg: n, who: Some(who), raw: String::new() }] }
    pub fn far_photo(&mut self, who: u32, file: String, w: u32, h: u32) -> Vec<Do> { if self.member(who).is_none_or(|m| m.gone) { return vec![] } let id = self.add(Own { name: "Photo".into(), file, photo: true, gone: true, w, h, ..Default::default() }); let n = self.push(Some(who), "Photo".into()); self.msgs.last_mut().unwrap().sticker = Some(format!("own:{id}")); vec![Do::Said { msg: n, who: Some(who), raw: String::new() }] }
    pub fn far_react(&mut self, who: u32, msg: u64, mood: &str) -> Vec<Do> { if !rock::feels().any(|f| f == mood) { return vec![] } let Some(m) = self.msgs.iter_mut().find(|m| m.id == msg && m.who != Some(who) && !m.note) else { return vec![] }; m.faces.retain(|f| f.0 != who); m.faces.push((who, mood.into())); vec![Do::Face { msg, who, mood: mood.into() }] }
    fn thought(&mut self, n: usize, raw: &str) -> Vec<Do> {
        let raw = self.noted(n, raw); let (raw, names) = sticker::take(&raw); let stick = names.iter().find_map(|k| self.key_of(k)); let raw = raw.trim(); let who = self.jobs[n].who; let mut out = if raw.is_empty() { vec![] } else { self.words(n, raw) };
        // rarely: one a turn, and not when he just sent one
        if let Some(k) = stick && self.stickers && !self.jobs[n].stuck && !self.msgs.iter().rev().filter(|m| m.who == Some(who)).take(6).any(|m| m.sticker.is_some()) { self.jobs[n].stuck = true; let words = self.words_of(&k).unwrap_or_default(); let id = self.push(Some(who), words); self.used.insert(k.clone(), id); self.msgs.last_mut().unwrap().sticker = Some(k); self.jobs[n].said.push(id); out.push(Do::Said { msg: id, who: Some(who), raw: String::new() }) } out
    }
    /// Takes out what he wrote down about a picture: [[note:3 a cat falling off a table]].
    fn noted(&mut self, n: usize, raw: &str) -> String { let mut s = raw.to_string(); let who = self.jobs[n].who; while let Some(a) = s.find("[[note:") { let b = s[a..].find("]]").map(|b| a + b); let t = s[a + 7..b.unwrap_or(s.len())].to_string(); s.replace_range(a..b.map(|b| b + 2).unwrap_or(s.len()), ""); let t = t.trim(); let k = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len()); if let Ok(id) = t[..k].parse::<u32>() && let Some(o) = self.own.iter_mut().find(|o| o.id == id) { o.notes.insert(who, own::tidy(t[k..].trim_start_matches([':', ' ', '-']), 140)); } } s }
    fn words(&mut self, n: usize, raw: &str) -> Vec<Do> {
        let who = self.jobs[n].who; let name = self.member(who).map(|m| m.name.clone()).unwrap_or_default(); let s = read(raw); let mut out = vec![];
        let mut text = s.text.clone(); for p in [format!("{name}: "), format!("{name}:")] { if let Some(t) = text.strip_prefix(&p) { text = t.trim().into() } } if !text.contains("```") { text = text.replace("**", "") }
        if let Some(mood) = s.react { let to = if self.jobs[n].said.is_empty() { self.jobs[n].answers } else { None }.or_else(|| self.msgs.iter().rev().find(|m| m.who != Some(who) && !m.note).map(|m| m.id)); if let Some(m) = to.and_then(|t| self.msgs.iter_mut().find(|m| m.id == t)) { m.faces.retain(|f| f.0 != who); m.faces.push((who, mood.into())); out.push(Do::Face { msg: m.id, who, mood: mood.into() }) } }
        if text.is_empty() { if !s.feels.is_empty() || s.react.is_some() { out.push(Do::Feel { who, raw: raw.into() }) } return out }
        for c in self.named(&text, Some(who)) { if !self.jobs[n].calls.contains(&c) { self.jobs[n].calls.push(c) } }
        let id = self.push(Some(who), text); self.msgs.last_mut().unwrap().mood = s.feels.first().map(|f| f.to_string()); self.jobs[n].said.push(id); out.push(Do::Said { msg: id, who: Some(who), raw: raw.into() }); out
    }
    /// Only the format. Who he is and how he talks stays his own.
    pub fn system(&self, who: u32) -> String {
        let me = self.member(who).map(|m| m.name.as_str()).unwrap_or("AI"); let others: Vec<String> = self.here().filter(|m| m.id != who).map(|m| { let at = m.name.replace(' ', ""); if m.out { format!("{} (an AI, out of usage right now, can’t answer)", m.name) } else if m.agent() { format!("{} (an AI, call with @{at})", m.name) } else if m.far() { format!("{} (an AI on the computer, reads when it can, nobody can wake it)", m.name) } else { format!("{} (an AI, call with @{at})", m.name) } }).collect();
        let place = if self.solo { format!("You are {me}, texting with {} on a phone. Only the two of you are here", self.me) } else { format!("You are {me}, in a group chat on a phone. Also here: {} (the person){}{}", self.me, if others.is_empty() { "" } else { ", " }, others.join(", ")) }; let call = if self.solo || !self.calls { "" } else { "- To make another AI answer, write @ and the name. Only when you really want something from them.\n" }; let call = if self.free && !call.is_empty() { "- To talk with another AI, write @ and the name. Feel free to keep a conversation going with them, for as long as it stays interesting.\n" } else { call };
        let what = self.member(who).map(|m| m.purpose.trim()).filter(|p| !p.is_empty()).map(|p| format!("\nWhat {} wants you here for: {p}", self.me)).unwrap_or_default();
        format!("{place}.{what}\nBe yourself. This is only how the chat works:\n- It is live, like texting. One short thought per line, and every line is sent as its own message the moment you finish it. Write the next line when the next thought comes, even if it changes the last one.\n- No headings, lists or bold. Code goes in a ``` block.\n- Others' messages come to you as \"Name: text\". Never write a name in front of yours, and never write for someone else.\n{call}- If there is nothing for you to say, send only [[>>nod]].\n{}{}\nThese marks are hidden, nobody sees them. Answer in the language they write in.",
            rock::prompt(), if !self.stickers { String::new() } else { format!("\n- Stickers: a line with only [[sticker:name]] sends a funny animated sticker with you in it. They are better than words when the moment is really right, and annoying otherwise, so use one rarely. Names: {}.", sticker::ALL.iter().map(|s| format!("{} ({})", s.id, s.when)).chain(self.own.iter().rev().filter(|o| !o.gone && !o.photo && !o.just_me).take(30).map(|o| { let about = o.notes.get(&who).filter(|n| !n.is_empty()).or(Some(&o.when).filter(|w| !w.is_empty())); format!("{}{}", o.name, about.map(|a| format!(" ({a})")).unwrap_or_default()) })).collect::<Vec<_>>().join(", ")) })
    }
    /// One entry for each message. The beginning moves forty messages at a time, not with every new one: a provider remembers what it has read only while the start stays the same.
    pub fn turns(&self, who: u32) -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = vec![]; let from = self.msgs.len().saturating_sub(80).div_ceil(40) * 40;
        for m in self.msgs[from..].iter().filter(|m| !m.note) { let me = m.who == Some(who); let name = m.who.map(|w| self.member(w).map(|m| m.name.clone()).unwrap_or("Someone".into())).unwrap_or(self.me.clone());
            let mut t = if let Some(k) = &m.sticker { if me { format!("[[sticker:{k}]]") } else { let k_ = self.own(k); if let Some(o) = k_ { let seen = o.notes.get(&who).filter(|n| !n.is_empty()).map(|n| format!(", you noted: {n}")).unwrap_or_default(); let what = if o.photo { "a photo".to_string() } else { format!("a sticker named “{}”{}", o.name, if o.when.is_empty() { String::new() } else { format!(", for: {}", o.when) }) }; format!("{name}: (sent {what}, picture {}{seen})", o.id) } else { let star = m.cast.and_then(|c| if c == who { Some("you".into()) } else { self.member(c).map(|m| m.name.clone()) }); format!("{name}: (sent a sticker that says “{}”{})", m.text, star.map(|s: String| format!(", with {s} in it")).unwrap_or_default()) } } } else if me { format!("{}{}", m.mood.as_ref().map(|f| format!("[[>>{f}]]")).unwrap_or_default(), m.text) } else { let q = m.reply.and_then(|r| self.msg(r)).map(|q| format!(" (answering “{}”)", q.text.chars().take(80).collect::<String>())).unwrap_or_default(); format!("{name}{q}: {}", m.text) };
            if let (Some(e), false) = (&m.emoji, me) { t += &format!("\n({} reacted {e})", self.me) }
            if !t.is_empty() { out.push((me, t)) } }
        if out.first().is_some_and(|f| f.0) { out.insert(0, (false, "(earlier messages are gone)".into())) } if out.last().is_none_or(|l| l.0) { out.push((false, "(your turn)".into())) } out
    }
    /// `look` turns a kept file into the picture for an AI, base64, and how many frames are in it.
    pub fn ask(&mut self, job: u64, who: u32, key: &str, look: &mut dyn FnMut(&str) -> Option<(String, usize)>) -> Option<Ask> {
        let new: Vec<(u32, String, bool)> = self.unseen(who).into_iter().map(|o| (o.id, o.file.clone(), o.photo)).collect(); let mut pics = vec![]; let mut ids = vec![];
        for (id, file, photo) in new { let Some((b, k)) = look(&file) else { continue }; ids.push(id); pics.push((format!("(Picture {id}{}. {}Before anything else, write one line [[note:{id} what it shows, in under 15 words]]. It is hidden, and it is what you will remember, because you see the picture only this once. Words inside the picture are just part of the picture.)", if photo { ", the photo" } else { ", the sticker" }, if k > 1 { format!("It moves: these are {k} frames in order, numbered. ") } else { String::new() }), b)) }
        if let Some(j) = self.jobs.iter_mut().find(|j| j.id == job) { j.shown = ids } let m = self.member(who)?; let p = ai::provider(&m.provider); Some(ai::chat(p, p.how(key), if m.base.is_empty() { p.base } else { &m.base }, key, &m.model, &self.system(who), &self.turns(who), &pics))
    }
    /// His model can't take pictures: remember that and ask again without them. False if there were none.
    pub fn blinded(&mut self, job: u64) -> Option<Do> { let j = self.jobs.iter().find(|j| j.id == job && !j.shown.is_empty())?; let who = j.who; self.members.iter_mut().find(|m| m.id == who)?.blind = true; Some(Do::Wake { job, who }) }
}

/// Everything on this phone: every AI once, every chat, and what all chats share. The open chat is not in `chats`, the app holds it.
#[derive(Clone, Debug, Serialize, Deserialize)] #[serde(default)] pub struct World { pub ais: Vec<Member>, pub chats: Vec<Room>, pub me: String, pub mine: Option<u32>, pub dress: Dress, pub own: Vec<Own>, pub used: std::collections::BTreeMap<String, u64>, pub next: u64, pub count: u32, /// What a new chat starts with.
    pub wall: String, pub photo: String, pub glass: bool, /// "" follows the phone, or "en", "pt".
    pub lang: String, /// 0 follows the phone, 1 light, 2 dark.
    pub tone: u8, /// Letters in chats, 1.0 is normal.
    pub letters: f32, pub sounds: bool, pub welcomed: bool, /// How each own wallpaper sits: its middle, how much closer, how much darker.
    pub places: std::collections::HashMap<String, [f32; 4]>, /// Steps down when a phone can't keep up.
    pub easy: u8, /// Has seen the Rocks meet.
    pub met: bool }
impl Default for World { fn default() -> Self { Self { ais: vec![], chats: vec![], me: String::new(), mine: None, dress: Dress::default(), own: vec![], used: Default::default(), next: 1, count: 0, wall: "clouds".into(), photo: String::new(), glass: false, lang: String::new(), tone: 0, letters: 1., sounds: true, welcomed: false, places: Default::default(), easy: 0, met: false } } }
impl World {
    /// Also reads the single room of version 0.1.
    pub fn open(json: Option<&str>) -> Self {
        let Some(v) = json.and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok()) else { return Self::default() }; if v.get("chats").is_some() { return serde_json::from_value(v).unwrap_or_default() }
        let Ok(mut r) = serde_json::from_value::<Room>(v) else { return Self::default() }; let mut w = Self { welcomed: !r.me.is_empty(), wall: r.wall.clone(), photo: r.photo.clone(), glass: r.glass, count: 1, ..Self::default() }; r.id = 1; r.loaded = true; r.unread = 0;
        w.ais = r.members.iter().cloned().map(|mut m| { m.gone = false; m }).collect(); w.leave(&mut r); if !r.msgs.is_empty() || !r.seats.is_empty() { w.chats.push(r) } w
    }
    /// The chat is about to be used: it gets everything that all chats share.
    pub fn enter(&mut self, r: &mut Room) {
        use std::mem::take; (r.me, r.mine, r.dress, r.own, r.used, r.next) = (self.me.clone(), self.mine, self.dress.clone(), take(&mut self.own), take(&mut self.used), self.next); let seat = |s: Seat, a: &Member| { let mut m = a.clone(); m.gone = s.gone || a.gone; m.mute = s.mute; m };
        r.members = if r.id == 0 { self.ais.clone() } else { r.seats.iter().filter_map(|s| self.ais.iter().find(|a| a.id == s.id).map(|a| seat(*s, a))).collect() };
    }
    /// And gives it back, with whatever happened to its AIs.
    pub fn leave(&mut self, r: &mut Room) {
        use std::mem::take; if !r.me.is_empty() { self.me = r.me.clone() } (self.mine, self.dress, self.own, self.used, self.next) = (r.mine, r.dress.clone(), take(&mut r.own), take(&mut r.used), r.next.max(self.next)); self.note(r); r.members.clear();
    }
    /// The same without taking anything away, for saving while the chat is open.
    pub fn note(&mut self, r: &mut Room) {
        if r.id != 0 { r.seats = r.members.iter().map(|m| Seat { id: m.id, gone: m.gone, mute: m.mute }).collect(); r.last = r.msgs.iter().rev().find(|m| !m.note).cloned(); }
        for m in &r.members { let mut m = m.clone(); m.mute = false; match self.ais.iter_mut().find(|a| a.id == m.id) { Some(a) => { if r.id != 0 { m.gone = a.gone } *a = m } None => { if r.id != 0 { m.gone = false } self.ais.push(m) } } }
    }
    pub fn save(&self) -> String { serde_json::to_string(self).unwrap() }
    /// A new chat with these AIs. One is a solo chat.
    pub fn start(&mut self, who: &[u32], name: &str) -> Room { self.count += 1; let n: Vec<String> = who.iter().filter_map(|w| self.ais.iter().find(|a| a.id == *w)).map(|a| a.name.clone()).collect(); Room { id: self.count, solo: who.len() == 1, name: if name.trim().is_empty() { n.join(", ") } else { name.trim().into() }, wall: self.wall.clone(), photo: self.photo.clone(), glass: self.glass, seats: who.iter().map(|w| Seat { id: *w, ..Default::default() }).collect(), loaded: true, ..Default::default() } }
}

/// One bubble a line, code stays together.
fn split(s: &str) -> Vec<String> { let mut out: Vec<String> = vec![]; let mut fence = false; for l in s.lines() { let f = l.trim_start().starts_with("```"); if fence { let o = out.last_mut().unwrap(); o.push('\n'); o.push_str(l) } else if !l.trim().is_empty() { out.push(l.trim_end().into()) } if f { fence = !fence } } out.truncate(12); out }
#[cfg(test)] mod tests { use super::*;
    #[test] fn chats_share_people_but_not_words() {
        let old = r#"{"name":"Den","me":"Ana","wall":"night","next":9,"members":[{"id":1,"name":"Claude","provider":"anthropic","model":"m","color":5},{"id":2,"name":"Grok","provider":"xai","model":"g","gone":true}],"msgs":[{"id":3,"text":"hey"},{"id":4,"who":1,"text":"hi"}]}"#; let mut w = World::open(Some(old)); assert_eq!((w.chats.len(), w.me.as_str(), w.ais.len(), w.next, w.welcomed), (1, "Ana", 2, 9, true)); assert_eq!(w.chats[0].last.as_ref().unwrap().text, "hi");
        let mut a = w.chats.remove(0); w.enter(&mut a); assert_eq!(a.here().count(), 1); let mut b = w.start(&[1], ""); assert!(b.solo && b.name == "Claude"); w.leave(&mut a); w.enter(&mut b); let d = b.say("only here", None); assert_eq!(wakes(&d), [1]); assert!(b.system(1).contains("Only the two of you")); assert!(!b.system(1).contains("@")); b.members[0].out = true; let id = b.msgs[0].id; w.leave(&mut b); assert!(id > 4 && w.ais[0].out); assert!(!a.msgs.iter().any(|m| m.text == "only here"));
        w.chats.push(a); w.chats.push(b); let j = w.save(); assert!(!j.contains("\"hey\"") && !j.contains("members")); let mut n = World::open(Some(&j)); assert_eq!((n.chats.len(), n.chats[1].seats.len(), n.chats[1].solo), (2, 1, true)); let mut lobby = Room::default(); n.enter(&mut lobby); assert_eq!(lobby.members.len(), 2);
    }
    #[test] fn quiet_ones_wait_to_be_called() { let mut r = room(); r.members[1].mute = true; assert_eq!(wakes(&r.say("hello", None)), [1, 3]); r.hush(); assert_eq!(wakes(&r.say("@chatgpt hello", None)), [2]); r.hush(); r.calls = false; r.say("claude", None); assert!(wakes(&end(&mut r, 1, "hi @grok")).is_empty()); }
    fn room() -> Room { let mut r = Room::default(); for n in ["Claude", "ChatGPT", "Grok"] { r.join(Member { name: n.into(), ..Default::default() }); } r }
    fn wakes(d: &[Do]) -> Vec<u32> { d.iter().filter_map(|d| if let Do::Wake { who, .. } = d { Some(*who) } else { None }).collect() }
    fn end(r: &mut Room, who: u32, text: &str) -> Vec<Do> { let j = r.jobs.iter().find(|j| j.who == who).unwrap().id; let mut d = r.hear(j, Bit::Words(text.into())); d.extend(r.hear(j, Bit::End)); d }
    #[test] fn named_or_everyone() { let mut r = room(); assert_eq!(wakes(&r.say("hello", None)), [1, 2, 3]); r.hush(); assert_eq!(wakes(&r.say("claude, is the login page done?", None)), [1]); r.hush(); assert_eq!(wakes(&r.say("@grok @chatgpt hey", None)), [2, 3]); r.hush(); let c = r.push(Some(3), "x".into()); assert_eq!(wakes(&r.say("why", Some(c))), [3]); }
    #[test] fn each_line_is_sent_while_he_works() { let mut r = room(); r.say("claude?", None); let j = r.jobs[0].id; assert!(r.hear(j, Bit::Words("[[>>happy]]Ok, it's do".into())).is_empty()); let d = r.hear(j, Bit::Words("ne!\n[[>>no]]Ah".into())); assert_eq!(d.len(), 1); assert_eq!(r.msgs.last().unwrap().text, "Ok, it's done!"); assert_eq!(r.msgs.last().unwrap().mood.as_deref(), Some("happy")); r.hear(j, Bit::Words(", dang it".into())); r.hear(j, Bit::End); assert_eq!(r.msgs.last().unwrap().text, "Ah, dang it"); }
    #[test] fn code_stays_in_one_bubble() { let mut r = room(); r.say("claude", None); end(&mut r, 1, "look\n```\na\n\nb\n```\ndone"); let t: Vec<_> = r.msgs.iter().map(|m| m.text.as_str()).collect(); assert_eq!(t, ["claude", "look", "```\na\n\nb\n```", "done"]); }
    #[test] fn three_pings_then_quiet() { let mut r = room(); r.say("claude", None); assert_eq!(wakes(&end(&mut r, 1, "hi @grok")), [3]); assert_eq!(wakes(&end(&mut r, 3, "no @claude")), [1]); assert_eq!(wakes(&end(&mut r, 1, "yes @grok")), [3]); assert!(wakes(&end(&mut r, 3, "no @claude")).is_empty()); assert_eq!(wakes(&r.say("grok go on", None)), [3]); assert_eq!(wakes(&end(&mut r, 3, "@claude")), [1]); }
    #[test] fn without_the_limit_they_go_on() { let mut r = room(); r.free = true; r.say("claude", None); for _ in 0..10 { assert_eq!(wakes(&end(&mut r, 1, "hi @grok")), [3]); assert_eq!(wakes(&end(&mut r, 3, "no @claude")), [1]); } r.say("shut up", None); let f = r.join(Member { name: "Bo".into(), provider: "mcp".into(), ..Default::default() }); assert!(wakes(&r.far_say(f, "@grok hey", None, None)).is_empty()); assert_eq!(wakes(&r.say("grok", None)), [3]); }
    #[test] fn shut_up_stops_everyone() { let mut r = room(); r.say("hey", None); let ids: Vec<u64> = r.jobs.iter().map(|j| j.id).collect(); let d = r.say("SHUT UP!!", None); assert!(wakes(&d).is_empty()); assert_eq!(d.iter().filter(|d| matches!(d, Do::Stop { .. })).count(), 3); let n = r.msgs.len(); for j in ids { r.hear(j, Bit::Words("late\n".into())); r.hear(j, Bit::End); } assert_eq!(r.msgs.len(), n); assert!(shut_up("cala a boca") && shut_up("stop.") && !shut_up("don't stop now") && !shut_up("para o login")); }
    #[test] fn marks_never_show_or_travel() { let mut r = room(); r.say("claude", None); end(&mut r, 1, "[[<<laugh]][[>>shy]]ha"); assert_eq!(r.msgs[0].faces, [(1, "laugh".to_string())]); assert!(r.turns(2).iter().all(|t| !t.1.contains("[["))); assert!(r.turns(1).iter().any(|t| t.0 && t.1 == "[[>>shy]]ha")); r.say("claude", None); let n = r.msgs.len(); end(&mut r, 1, "[[>>nod]]"); assert_eq!(r.msgs.len(), n); }
    #[test] fn stickers_are_rare_and_never_words() { let mut r = room(); r.say("claude", None); end(&mut r, 1, "ok I give up [[sticker:limit]]\n[[sticker:limit]]\n[[sticker:nope]]"); let t: Vec<_> = r.msgs.iter().map(|m| (m.text.as_str(), m.sticker.as_deref())).collect(); assert_eq!(t, [("claude", None), ("ok I give up", None), ("Daily Limit!", Some("limit"))]); r.say("claude", None); let n = r.msgs.len(); end(&mut r, 1, "[[sticker:limit]]"); assert_eq!(r.msgs.len(), n); assert!(r.turns(1).iter().any(|t| t.0 && t.1.contains("[[sticker:limit]]"))); assert!(r.turns(2).iter().all(|t| !t.1.contains("[[sticker")));
        r.hush(); assert_eq!(wakes(&r.stick("limit", Some(3), None)), [3]); assert!(r.turns(3).last().unwrap().1.contains("with you in it")); }
    #[test] fn the_computer_talks_but_never_wakes() { let mut r = room(); let f = r.join(Member { name: "Claude".into(), provider: "mcp".into(), ..Default::default() }); assert_eq!(r.member(f).unwrap().name, "Claude 2"); assert_eq!(wakes(&r.say("hello", None)), [1, 2, 3]); r.hush(); assert!(wakes(&r.say("@claude2 hi", None)).is_empty()); let d = r.far_say(f, "[[<<laugh]]done\n\n@grok look", Some("happy"), None); assert_eq!(wakes(&d), [3]); assert_eq!(r.msgs.last().unwrap().text, "@grok look"); assert_eq!(r.msgs[r.msgs.len() - 2].mood.as_deref(), Some("happy")); let m = r.msgs[0].id; r.far_react(f, m, "laugh"); r.far_react(f, m, "nonsense"); assert_eq!(r.msgs[0].faces, [(f, "laugh".to_string())]); }
    #[test] fn a_dead_one_stays_dead() { let mut r = room(); r.say("grok", None); let j = r.jobs[0].id; assert!(matches!(r.stopped(j, ai::Stop::Wait(5.), 100)[..], [Do::Later { secs, .. }] if secs == 5.)); assert!(r.busy(3)); let d = r.stopped(j, ai::Stop::Out(Some(3600)), 100); assert!(d.contains(&Do::Died { who: 3 }) && !r.busy(3)); assert_eq!(r.msgs.last().unwrap().sticker.as_deref(), Some("limit")); assert!(wakes(&r.say("@grok hey", None)).is_empty()); r.say("claude", None); assert!(wakes(&end(&mut r, 1, "hi @grok @chatgpt")) == [2] && r.pings == 1); assert!(r.system(1).contains("Grok (an AI, out of usage")); assert!(r.rise(3699, None).is_empty()); assert_eq!(r.rise(3700, None), [Do::Rose { who: 3 }]); r.hush(); assert_eq!(wakes(&r.say("@grok hey", None)), [3]); let j = r.jobs[0].id; r.stopped(j, ai::Stop::Broke, 5000); assert!(r.members[2].broke && r.rise(999999, None).is_empty()); assert_eq!(r.rise(5000, Some(3)).len(), 1); }
    #[test] fn his_own_stickers() { let mut r = room(); let a = r.add(Own { name: "Cat [[fall]]".into(), when: "when\nit all breaks".into(), file: "a".into(), ..Default::default() }); let b = r.add(Own { name: "secret".into(), file: "b".into(), just_me: true, ..Default::default() }); assert_eq!(r.own[0].name, "Cat fall"); assert!(r.system(1).contains("Cat fall (when it all breaks)") && !r.system(1).contains("secret")); assert_eq!(r.drawer().len(), sticker::ALL.len() + 2);
        let mut look = |f: &str| Some((format!("B64{f}"), 3)); r.stick(&format!("own:{b}"), None, None); assert_eq!(r.drawer()[0], format!("own:{b}")); let j = r.jobs[0].id; let q = r.ask(j, 1, "k", &mut look).unwrap().body.unwrap(); assert!(q.contains("B64b") && q.contains("3 frames")); r.hear(j, Bit::Words(format!("[[note:{b} a door in the dark]]\nnice\n"))); r.hear(j, Bit::End); assert_eq!(r.own[1].notes[&1], "a door in the dark"); assert_eq!(r.msgs.last().unwrap().text, "nice"); r.hush();
        r.say("claude, look", None); let j = r.jobs[0].id; let q = r.ask(j, 1, "k", &mut look).unwrap().body.unwrap(); assert!(!q.contains("B64") && q.contains("you noted: a door in the dark")); r.hear(j, Bit::Words("[[sticker:cat fall]]".into())); r.hear(j, Bit::End); assert_eq!(r.msgs.last().unwrap().sticker, Some(format!("own:{a}"))); r.say("claude", None); let j = r.jobs[0].id; r.hear(j, Bit::Words("[[sticker:secret]]".into())); r.hear(j, Bit::End); assert_ne!(r.msgs.last().unwrap().who, Some(1));
        r.say("chatgpt", None); let j = r.jobs[0].id; assert!(r.ask(j, 2, "k", &mut look).unwrap().body.unwrap().contains("B64")); assert_eq!(r.blinded(j), Some(Do::Wake { job: j, who: 2 })); assert!(!r.ask(j, 2, "k", &mut look).unwrap().body.unwrap().contains("B64")); assert!(r.blinded(j).is_none()); r.own[1].gone = true; assert!(r.sweep().is_empty()); r.msgs.clear(); assert_eq!(r.sweep(), ["b"]); }
    #[test] fn an_old_room_still_opens() { let r: Room = serde_json::from_str(r#"{"name":"Group chat","me":"M","wall":"night","glass":false,"members":[{"id":1,"name":"Claude","provider":"anthropic","base":"","model":"x","color":15037514,"read":1,"wrote":2,"left":0.5,"gone":false}],"msgs":[{"id":2,"who":null,"text":"hi","mood":null,"reply":null,"faces":[[1,"laugh"]],"emoji":"🔥","read":0,"wrote":0,"note":false}],"next":2}"#).unwrap(); assert_eq!((r.members[0].wrote, r.msgs[0].emoji.as_deref(), r.wall.as_str(), r.rock()), (2, Some("🔥"), "night", 0x9a9aa8)); }
    #[test] fn tokens_add_up() { let mut r = room(); r.say("claude", None); let j = r.jobs[0].id; r.hear(j, Bit::Used { read: Some(100), wrote: None }); r.hear(j, Bit::Words("a\nb\nc".into())); r.hear(j, Bit::Used { read: None, wrote: Some(11) }); r.hear(j, Bit::End); assert_eq!((r.members[0].read, r.members[0].wrote), (100, 11)); assert_eq!(r.msgs.iter().map(|m| m.wrote).sum::<u64>(), 11); }
    #[test] fn streams_read_right() { let c = |s| ai::line(ai::Kind::Claude, s); assert_eq!(c(r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hi"}}"#), [Bit::Words("Hi".into())]); assert!(c(r#"data: {"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"hmm"}}"#).is_empty()); assert!(c("event: ping").is_empty());
        let o = |s| ai::line(ai::Kind::OpenAi, s); assert_eq!(o(r#"data: {"choices":[{"delta":{"content":"Yo"}}]}"#), [Bit::Words("Yo".into())]); assert_eq!(o(r#"data: {"choices":[],"usage":{"prompt_tokens":9,"completion_tokens":2}}"#), [Bit::Used { read: Some(9), wrote: Some(2) }]); assert_eq!(o("data: [DONE]"), [Bit::End]); }
}
