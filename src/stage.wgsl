struct F { size: vec2f, scale: f32, pad: f32 }
@group(0) @binding(0) var<uniform> f: F;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct I { @location(0) box: vec4f, @location(1) uv: vec4f, @location(2) color: vec4f, @location(3) radii: vec4f, @location(4) bite: vec4f }
struct V { @builtin(position) pos: vec4f, @location(0) p: vec2f, @location(1) uv: vec2f, @location(2) @interpolate(flat) box: vec4f, @location(3) @interpolate(flat) color: vec4f, @location(4) @interpolate(flat) radii: vec4f, @location(5) @interpolate(flat) bite: vec4f, @location(6) @interpolate(flat) uv0: vec4f }

@vertex fn vs(@builtin(vertex_index) n: u32, i: I) -> V {
    let c = vec2f(f32(n & 1u), f32(n >> 1u)); let grow = i.bite.w;
    let p = mix(i.box.xy - grow, i.box.xy + i.box.zw + grow, c); let q = p * f.scale / f.size;
    return V(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), p, mix(i.uv.xy, i.uv.zw, c), i.box, i.color, i.radii, i.bite, i.uv);
}
// one rounded box, every corner its own radius: top left, top right, bottom right, bottom left
fn rbox(p: vec2f, b: vec4f, r4: vec4f) -> f32 {
    let q = p - b.xy - b.zw * 0.5; let left = q.x < 0.0; let top = q.y < 0.0;
    let r = select(select(r4.z, r4.w, left), select(r4.y, r4.x, left), top);
    let d = abs(q) - b.zw * 0.5 + r; return min(max(d.x, d.y), 0.0) + length(max(d, vec2f(0.0))) - r;
}
@fragment fn fs_shape(v: V) -> @location(0) vec4f {
    var d = rbox(v.p, v.box, v.radii);
    // the Rock bites a round piece off, and both tips stay soft
    if (v.bite.z > 0.0) { let c = v.bite.z - distance(v.p, v.bite.xy); let r = 3.5; let u = max(vec2f(r + d, r + c), vec2f(0.0)); d = min(-r, max(d, c)) + length(u); }
    let soft = max(v.bite.w - 1.0, 0.0);
    let a = select(clamp(0.5 - d * f.scale, 0.0, 1.0), 1.0 - smoothstep(-soft, soft, d), soft > 0.0) * v.color.a;
    return vec4f(v.color.rgb * a, a);
}
@fragment fn fs_pic(v: V) -> @location(0) vec4f {
    var c = textureSampleLevel(tex, samp, v.uv, 0.0) * v.color.a;
    if (v.radii.x > 0.0) { c *= clamp(0.5 - rbox(v.p, v.box, v.radii) * f.scale, 0.0, 1.0); }
    return c;
}
// a tinted mark: the picture is only its shape
@fragment fn fs_mark(v: V) -> @location(0) vec4f { let a = textureSampleLevel(tex, samp, v.uv, 0.0).a * v.color.a; return vec4f(v.color.rgb * a, a); }

// A whole Rock, for crowds: the same ball and eyes the engine draws, without what he wears. uv: yaw, pitch, left lid, right lid. radii: roll, how happy, size of the eyes, how dark his eyes are.
@fragment fn fs_rock(v: V) -> @location(0) vec4f {
    let r = v.box.z * 0.5; let q0 = (v.p - v.box.xy - v.box.zw * 0.5) / r; let d = (length(q0) - 1.0) * r; let a = clamp(0.5 - d * f.scale, 0.0, 1.0) * v.color.a; if (a <= 0.0) { discard; }
    let s = sin(-v.radii.x); let c = cos(-v.radii.x); let p = clamp(vec2f(q0.x * c - q0.y * s, q0.x * s + q0.y * c), vec2f(-0.999), vec2f(0.999)); let lat = asin(p.y); let lon = asin(clamp(p.x / max(cos(lat), 0.001), -1.0, 1.0)); var ink = 0.0; let glad = v.radii.y; let big = 0.235 * v.radii.z;
    for (var i = 0; i < 2; i++) { let side = f32(i) * 2.0 - 1.0; var mid = v.uv0.x + side * 0.38; mid -= 6.2831853 * floor(mid / 6.2831853 + 0.5); if (abs(mid) > 1.75) { continue; }
        let o = v.uv0.z * (1.0 - f32(i)) + v.uv0.w * f32(i); let h = mix(mix(0.058, big, o), 0.072, glad); let w = max(h, mix(big * (1.1 - 0.1 * o), big * 1.14, glad)); let l = w - h; var q = vec2f(lon - mid, lat - v.uv0.y + 0.06); q.y -= 0.13 * glad * (min(q.x * q.x / max(l * l, 0.0001), 1.0) - 0.5);
        let e = length(vec2f(max(abs(q.x) - l, 0.0), q.y)) - h; ink = max(ink, clamp(0.5 - e * r * f.scale, 0.0, 1.0)); }
    let col = mix(v.color.rgb, vec3f(v.radii.w), ink); return vec4f(col * a, a);
}
