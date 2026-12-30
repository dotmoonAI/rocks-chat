//! The phone side: one Java activity owns the surface, the text box and the locked keys. Everything else happens on our own thread.
use crate::{ai::Ask, chat::*, stage::Stage};
use glass::SCENE_FORMAT;
use jni::{JNIEnv, JavaVM, objects::{GlobalRef, JClass, JObject, JString, JValue}, sys::{jfloat, jint, jlong}};
use std::{ffi::c_void, ptr::NonNull, sync::{Mutex, OnceLock, atomic::{AtomicBool, Ordering::Relaxed}, mpsc::*}, time::{Duration, Instant}};

#[link(name = "android")] unsafe extern "C" { fn ANativeWindow_fromSurface(env: *mut c_void, s: *mut c_void) -> *mut c_void; fn ANativeWindow_release(w: *mut c_void); }
#[link(name = "log")] unsafe extern "C" { fn __android_log_write(p: i32, tag: *const i8, text: *const i8) -> i32; }
pub fn log(s: &str) { let t = std::ffi::CString::new(s.replace('\0', "")).unwrap(); unsafe { __android_log_write(4, c"RocksChat".as_ptr() as _, t.as_ptr() as _); } }

enum Ev { In(In), Surface(usize, u32, u32), Gone(Sender<()>), Inset(f32, f32), Sleep(bool) }
static TX: OnceLock<Mutex<Sender<Ev>>> = OnceLock::new();
fn send(e: Ev) { if let Some(t) = TX.get() { let _ = t.lock().unwrap().send(e); } }

static SAVER: AtomicBool = AtomicBool::new(false); static LOST: AtomicBool = AtomicBool::new(false);
type Make = Box<dyn FnOnce() -> String + Send>;
enum Job { Write(String, Make), Done(Sender<()>) }
/// Files are written off the frame, one after the other, and never half.
fn desk() -> Sender<Job> { let (tx, rx) = channel(); let _ = std::thread::Builder::new().name("files".into()).spawn(move || for j in rx { match j { Job::Write(p, f) => put(&p, f().as_bytes()), Job::Done(t) => { let _ = t.send(()); } } }); tx }
fn put(p: &str, b: &[u8]) { let n = format!("{p}.new"); if let Err(e) = std::fs::write(&n, b).and_then(|_| std::fs::rename(&n, p)) { log(&format!("couldn't write: {e}")) } }
struct Phone { vm: JavaVM, act: GlobalRef, dir: String, up: bool, desk: Sender<Job>, busy: bool }
impl Phone {
    fn call(&self, name: &str, sig: &str, f: impl FnOnce(&mut JNIEnv) -> Vec<jni::objects::JValueOwned<'static>>) { let mut e = self.vm.attach_current_thread_as_daemon().unwrap(); let _ = e.with_local_frame(16, |e| -> jni::errors::Result<()> { let a = f(e); let v: Vec<JValue> = a.iter().map(|v| v.borrow()).collect(); e.call_method(&self.act, name, sig, &v)?; Ok(()) }); if e.exception_check().unwrap_or(false) { let _ = e.exception_describe(); let _ = e.exception_clear(); } }
    /// Only our own plain names, never a way out of the folder.
    fn at(&self, n: &str) -> Option<String> { (!n.is_empty() && !n.starts_with('.') && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')).then(|| format!("{}/{n}", self.dir)) }
    fn settle(&mut self) { if std::mem::take(&mut self.busy) { let (t, r) = channel(); let _ = self.desk.send(Job::Done(t)); let _ = r.recv_timeout(Duration::from_secs(4)); } }
    fn s(e: &mut JNIEnv, t: &str) -> jni::objects::JValueOwned<'static> { let s = e.new_string(t).unwrap(); jni::objects::JValueOwned::Object(unsafe { JObject::from_raw(s.into_raw()) }) }
}
type O = jni::objects::JValueOwned<'static>;
const S: &str = "Ljava/lang/String;";
impl Host for Phone {
    fn net(&mut self, job: u64, a: Ask) { let h = a.headers.iter().map(|(k, v)| format!("{k}\n{v}")).collect::<Vec<_>>().join("\n"); self.call("net", &format!("(J{S}{S}{S})V"), |e| vec![O::Long(job as i64), Self::s(e, &a.url), Self::s(e, &h), Self::s(e, a.body.as_deref().unwrap_or(""))]) }
    fn stop(&mut self, job: u64) { self.call("halt", "(J)V", |_| vec![O::Long(job as i64)]) }
    fn field(&mut self, f: Option<Field>) { let f = f.unwrap_or(Field { which: 255, rect: [0.; 4], size: 10., white: true, hint: String::new(), secret: false, lines: 1 }); self.call("field", &format!("(IFFFFFZ{S}ZI)V"), |e| vec![O::Int(f.which as i32), O::Float(f.rect[0]), O::Float(f.rect[1]), O::Float(f.rect[2]), O::Float(f.rect[3]), O::Float(f.size), O::Bool(f.white as u8), Self::s(e, &f.hint), O::Bool(f.secret as u8), O::Int(f.lines as i32)]) }
    fn clear(&mut self) { self.call("clear", "()V", |_| vec![]) } fn keys(&mut self, up: bool) { self.up = up; self.call("keys", "(Z)V", |_| vec![O::Bool(up as u8)]) } fn buzz(&mut self) { self.call("buzz", "()V", |_| vec![]) } fn bars(&mut self, w: bool) { self.call("bars", "(Z)V", |_| vec![O::Bool(w as u8)]) }
    fn leave(&mut self) { self.call("leave", "()V", |_| vec![]) }
    fn copy(&mut self, t: &str) { self.call("copy", &format!("({S})V"), |e| vec![Self::s(e, t)]) }
    fn save(&mut self, n: &str, make: Make) { if let Some(p) = self.at(n) { self.busy = true; let _ = self.desk.send(Job::Write(p, make)); } }
    fn file(&mut self, n: &str) -> Option<Vec<u8>> { self.settle(); std::fs::read(self.at(n)?).ok() }
    fn forget(&mut self, n: &str) { self.settle(); if let Some(p) = self.at(n) { let _ = std::fs::remove_file(p); } }
    fn keep(&mut self, n: &str, b: &[u8]) { if let Some(p) = self.at(n) { put(&p, b) } }
    fn wipe(&mut self) { self.settle(); for f in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() { if f.file_type().is_ok_and(|t| t.is_file()) { let _ = std::fs::remove_file(f.path()); } } self.call("wipe", "()V", |_| vec![]) }
    fn open(&mut self, u: &str) { if u.starts_with("https://") { self.call("open", &format!("({S})V"), |e| vec![Self::s(e, u)]) } }
    fn fill(&mut self, t: &str) { self.call("fill", &format!("({S})V"), |e| vec![Self::s(e, t)]) }
    fn pick(&mut self, w: u8) { self.call("pick", "(I)V", |_| vec![O::Int(w as i32)]) }
    fn update(&mut self, u: &str, h: &str) { self.call("update", &format!("({S}{S})V"), |e| vec![Self::s(e, u), Self::s(e, h)]) }
    fn saving(&self) -> bool { SAVER.load(Relaxed) }
    fn clock(&mut self, at: u64) -> String { let Ok(mut e) = self.vm.attach_current_thread_as_daemon() else { return String::new() }; let r = e.with_local_frame(8, |e| -> jni::errors::Result<String> { let r = e.call_method(&self.act, "clock", format!("(J){S}"), &[JValue::Long(at as i64)])?.l()?; let s = JString::from(r); let t: String = e.get_string(&s)?.into(); Ok(t) }); if e.exception_check().unwrap_or(false) { let _ = e.exception_clear(); } r.unwrap_or_default() }
    fn key(&mut self, slot: &str, set: Option<&str>) -> Option<String> {
        let mut e = self.vm.attach_current_thread_as_daemon().ok()?; let r = e.with_local_frame(8, |e| -> jni::errors::Result<Option<String>> { let a = e.new_string(slot)?; let b = match set { Some(s) => JObject::from(e.new_string(s)?), None => JObject::null() }; let r = e.call_method(&self.act, "key", format!("({S}{S}){S}"), &[JValue::Object(&a), JValue::Object(&b)])?.l()?; if r.is_null() { return Ok(None) } let s = JString::from(r); let t: String = e.get_string(&s)?.into(); Ok(Some(t)) }); if e.exception_check().unwrap_or(false) { let _ = e.exception_clear(); } r.ok().flatten()
    }
}
struct Screen { surface: wgpu::Surface<'static>, conf: wgpu::SurfaceConfiguration, win: *mut c_void }
struct Gpu { inst: wgpu::Instance, dev: Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> }
impl Gpu {
    fn open(&mut self, win: usize, w: u32, h: u32) -> Result<Screen, String> {
        let win = win as *mut c_void; let raw = raw_window_handle::AndroidNdkWindowHandle::new(NonNull::new(win).ok_or("no window")?);
        let surface = unsafe { self.inst.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle { raw_display_handle: Some(raw_window_handle::RawDisplayHandle::Android(raw_window_handle::AndroidDisplayHandle::new())), raw_window_handle: raw_window_handle::RawWindowHandle::AndroidNdk(raw) }) }.map_err(|e| format!("surface: {e}"))?;
        if self.dev.is_none() { let a = pollster::block_on(self.inst.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).map_err(|e| format!("This phone has no Vulkan graphics ({e})"))?; log(&format!("{:?}", a.get_info())); let l = a.limits(); let (d, q) = pollster::block_on(a.request_device(&wgpu::DeviceDescriptor { required_limits: l, ..Default::default() })).map_err(|e| format!("device: {e}"))?; d.set_device_lost_callback(|why, s| { log(&format!("the graphics chip let go: {why:?} {s}")); LOST.store(true, Relaxed) }); d.on_uncaptured_error(std::sync::Arc::new(|e| log(&format!("graphics: {e}")))); self.dev = Some((a, d, q)); }
        let (a, d, _) = self.dev.as_ref().unwrap(); let c = surface.get_capabilities(a); if !c.formats.contains(&SCENE_FORMAT) { return Err(format!("no fitting screen format: {:?}", c.formats)) }
        let conf = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format: SCENE_FORMAT, width: w, height: h, present_mode: wgpu::PresentMode::Fifo, alpha_mode: c.alpha_modes[0], view_formats: vec![], desired_maximum_frame_latency: 2, ..surface.get_default_config(a, w, h).ok_or("no config")? }; surface.configure(d, &conf); Ok(Screen { surface, conf, win })
    }
}
fn run(phone: Phone, rx: Receiver<Ev>) {
    let dir = phone.dir.clone(); let mut phone = Some(phone); let mut desc = wgpu::InstanceDescriptor::new_without_display_handle(); desc.backends = wgpu::Backends::VULKAN; let mut gpu = Gpu { inst: wgpu::Instance::new(desc), dev: None };
    let mut screen: Option<Screen> = None; let mut stage: Option<Stage> = None; let mut app: Option<App<Phone>> = None; let mut inset = (0f32, 0f32); let mut then = Instant::now(); let mut early: Vec<In> = vec![]; let mut asleep = false; let mut shrunk = false;
    loop {
        // no screen: just listen. AIs can still finish what they are saying.
        let mut list = vec![]; if screen.is_none() || asleep { match rx.recv() { Ok(e) => list.push(e), Err(_) => return } } while let Ok(e) = rx.try_recv() { list.push(e) }
        for e in list { match e {
            Ev::In(mut i) => { if let In::Down(p) | In::Move(p) | In::Up(p) = &mut i { let k = app.as_ref().map(|a| a.scale()).unwrap_or(1.); *p = [p[0] / k, p[1] / k] } match &mut app { Some(a) => a.on(i), None => early.push(i) } }
            Ev::Inset(t, b) => { inset = (t, b); if let Some(a) = &mut app { (a.top, a.bottom) = (t / a.scale(), b / a.scale()); a.still = 0. } }
            Ev::Sleep(s) => { if s && let Some(a) = &mut app { a.on(In::Hide); a.host.settle() } asleep = s; then = Instant::now(); if let Some(a) = &mut app { a.still = 0. } }
            Ev::Gone(ok) => { if let Some(s) = screen.take() { drop(s.surface); unsafe { ANativeWindow_release(s.win) } } let _ = ok.send(()); }
            Ev::Surface(win, w, h) => {
                if let Some(s) = &mut screen && s.win as usize == win { unsafe { ANativeWindow_release(win as *mut c_void) } s.conf.width = w; s.conf.height = h; s.surface.configure(&gpu.dev.as_ref().unwrap().1, &s.conf); } else { if let Some(s) = screen.take() { drop(s.surface); unsafe { ANativeWindow_release(s.win) } } match gpu.open(win, w, h) { Ok(s) => screen = Some(s), Err(e) => { log(&e); let p = app.as_ref().map(|a| &a.host).or(phone.as_ref()).unwrap(); p.call("trouble", &format!("({S})V"), |v| vec![Phone::s(v, &e)]); continue } } }
                let (_, d, q) = gpu.dev.as_ref().unwrap(); let scale = w.min(h) as f32 / 412.; match &mut stage { Some(s) => s.resize([w, h], scale), None => stage = Some(Stage::new(d, q, SCENE_FORMAT, [w, h], scale)) }
                match &mut app { Some(a) => a.size([w, h]), None => { let saved = std::fs::read_to_string(format!("{dir}/world.json")).or_else(|_| std::fs::read_to_string(format!("{dir}/room.json"))).ok(); let mut a = App::new(phone.take().unwrap(), saved.as_deref(), Some("/system/fonts"), stage.as_mut().unwrap(), [w, h]); let i = gpu.dev.as_ref().unwrap().0.get_info(); a.meter.gpu = format!("{} {}", i.name, i.driver_info); for i in early.drain(..) { a.on(i) } app = Some(a) } }
                let a = app.as_mut().unwrap(); (a.top, a.bottom) = (inset.0 / a.scale(), inset.1 / a.scale()); then = Instant::now(); }
        } }
        // the chip was taken away from us: a new one, and every picture on it again
        if LOST.swap(false, Relaxed) && let Some(s) = screen.take() { let (win, w, h) = (s.win as usize, s.conf.width, s.conf.height); drop(s.surface); stage = None; gpu.dev = None; match gpu.open(win, w, h) { Ok(n) => { let (_, d, q) = gpu.dev.as_ref().unwrap(); stage = Some(Stage::new(d, q, SCENE_FORMAT, [w, h], w.min(h) as f32 / 412.)); screen = Some(n); if let Some(a) = &mut app { a.again() } } Err(e) => { log(&e); unsafe { ANativeWindow_release(win as *mut c_void) } } } }
        let (Some(s), Some(st), Some(a)) = (&screen, &mut stage, &mut app) else { continue }; if asleep { continue }
        if a.easy() > 1 && !shrunk { shrunk = true; a.host.call("shrink", "()V", |_| vec![]) }
        // nothing going on: the Rocks still look around, just at half the pace
        if !a.lively() { std::thread::sleep(Duration::from_millis(24)) }
        let (_, d, q) = gpu.dev.as_ref().unwrap(); let f = match s.surface.get_current_texture() { wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f, _ => { std::thread::sleep(Duration::from_millis(8)); s.surface.configure(d, &s.conf); continue } };
        let now = Instant::now(); let dt = now.duration_since(then).as_secs_f32().min(0.05); then = now; let l = a.frame(st, dt); let mut e = d.create_command_encoder(&Default::default()); st.render(&mut e, &f.texture.create_view(&Default::default()), &l); q.submit([e.finish()]); q.present(f);
    }
}
fn text(e: &mut JNIEnv, s: &JString) -> String { if s.is_null() { return String::new() } e.get_string(s).map(|s| s.into()).unwrap_or_default() }
macro_rules! java { ($name:ident($e:ident $(, $a:ident: $t:ty)*) $b:block) => { #[unsafe(no_mangle)] pub extern "system" fn $name<'l>(#[allow(unused_mut, unused_variables)] mut $e: JNIEnv<'l>, _c: JClass<'l> $(, $a: $t)*) $b }; }
java!(Java_com_dotmoon_rockschat_Main_start(e, act: JObject<'l>, dir: JString<'l>) {
    let dir = text(&mut e, &dir); let crash = format!("{dir}/crash.txt"); std::panic::set_hook(Box::new(move |p| { let s = format!("{p}"); log(&s); let _ = std::fs::write(&crash, s); }));
    let phone = Phone { vm: e.get_java_vm().unwrap(), act: e.new_global_ref(act).unwrap(), dir, up: false, desk: desk(), busy: false }; let (tx, rx) = channel(); match TX.get() { Some(t) => *t.lock().unwrap() = tx, None => { let _ = TX.set(Mutex::new(tx)); } } std::thread::Builder::new().name("rocks".into()).stack_size(8 << 20).spawn(move || run(phone, rx)).unwrap(); });
java!(Java_com_dotmoon_rockschat_Main_surface(e, s: JObject<'l>, w: jint, h: jint) { let win = unsafe { ANativeWindow_fromSurface(e.get_raw() as _, s.as_raw() as _) }; if !win.is_null() { send(Ev::Surface(win as usize, w as u32, h as u32)) } });
java!(Java_com_dotmoon_rockschat_Main_gone(e) { let (tx, rx) = channel(); send(Ev::Gone(tx)); let _ = rx.recv_timeout(Duration::from_secs(2)); });
java!(Java_com_dotmoon_rockschat_Main_sleep(e, s: jint) { send(Ev::Sleep(s != 0)) });
java!(Java_com_dotmoon_rockschat_Main_inset(e, t: jfloat, b: jfloat) { send(Ev::Inset(t, b)) });
java!(Java_com_dotmoon_rockschat_Main_touch(e, k: jint, x: jfloat, y: jfloat) { let p = [x, y]; send(Ev::In(match k { 0 => In::Down(p), 1 => In::Up(p), 2 => In::Move(p), _ => In::Cancel })) });
java!(Java_com_dotmoon_rockschat_Main_typed(e, s: JString<'l>) { let s = text(&mut e, &s); send(Ev::In(In::Typed(s))) });
java!(Java_com_dotmoon_rockschat_Main_enter(e) { send(Ev::In(In::Enter)) });
java!(Java_com_dotmoon_rockschat_Main_back(e) { send(Ev::In(In::Back)) });
java!(Java_com_dotmoon_rockschat_Main_head(e, job: jlong, code: jint, h: JString<'l>) { let h = text(&mut e, &h); let l: Vec<&str> = h.split('\n').collect(); send(Ev::In(In::Head(job as u64, code, l.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0].to_string(), c[1].to_string())).collect()))) });
java!(Java_com_dotmoon_rockschat_Main_line(e, job: jlong, s: JString<'l>) { let s = text(&mut e, &s); send(Ev::In(In::Line(job as u64, s))) });
java!(Java_com_dotmoon_rockschat_Main_over(e, job: jlong, code: jint, s: JString<'l>) { let s = text(&mut e, &s); send(Ev::In(In::Over(job as u64, code, s))) });
java!(Java_com_dotmoon_rockschat_Main_picked(e, w: jint, s: JString<'l>) { let s = text(&mut e, &s); send(Ev::In(In::Picked(w as u8, s))) });
java!(Java_com_dotmoon_rockschat_Main_fresh(e, n: jint) { send(Ev::In(In::Update(n))) });
java!(Java_com_dotmoon_rockschat_Main_mode(e, dark: jint, pt: jint, saver: jint) { SAVER.store(saver != 0, Relaxed); send(Ev::In(In::Tongue(pt != 0))); send(Ev::In(In::Dark(dark != 0))) });
#[unsafe(no_mangle)] pub extern "C" fn rocks_check() -> u64 { crate::check::check() }
