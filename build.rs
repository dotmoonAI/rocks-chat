//! The shaders go into the app without their notes and names.
fn main() { for (from, to) in [("src/stage.wgsl", "stage.wgsl")] { println!("cargo:rerun-if-changed={from}"); std::fs::write(format!("{}/{to}", std::env::var("OUT_DIR").unwrap()), plain(&std::fs::read_to_string(from).unwrap())).unwrap() } }
fn plain(src: &str) -> String {
    let mut m = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    let types: Vec<_> = m.types.iter().filter(|t| matches!(t.1.inner, naga::TypeInner::Struct { .. })).map(|(h, t)| { let mut t = t.clone(); if let naga::TypeInner::Struct { members, .. } = &mut t.inner { t.name = Some(format!("T{}", h.index())); for m in members { m.name = None } } (h, t) }).collect(); for (h, t) in types { m.types.replace(h, t) }
    for (_, g) in m.global_variables.iter_mut() { g.name = None } for (_, c) in m.constants.iter_mut() { c.name = None } let clean = |f: &mut naga::Function| { for a in &mut f.arguments { a.name = None } for (_, l) in f.local_variables.iter_mut() { l.name = None } f.named_expressions.clear() };
    for (_, f) in m.functions.iter_mut() { f.name = None; clean(f) } for e in &mut m.entry_points { clean(&mut e.function) }
    let i = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m).unwrap(); naga::back::wgsl::write_string(&m, &i, naga::back::wgsl::WriterFlags::empty()).unwrap()
}
