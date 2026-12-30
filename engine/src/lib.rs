pub mod gear;
pub mod icons;
pub mod rock;
pub mod spring;

use bytemuck::{Pod, Zeroable};
use icons::Glyph;
use std::collections::HashMap;

pub type P = [f32; 2];
pub const NO_GROUP: u32 = u32::MAX;
pub const AUTO: [f32; 4] = [0.0; 4];
pub const BLACK: [f32; 4] = [0.03, 0.03, 0.04, 1.0];
pub const WHITE: [f32; 4] = [1.0; 4];

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct Frame { size: P, scale: f32, levels: f32, light: P, pad: P }

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Shape { pub c: P, pub h: P, pub r: f32, pub n: f32, pad: P }
impl Shape {
    pub fn capsule(c: P, h: P) -> Self { Self::card(c, h, h[0].min(h[1]), 2.0) }
    pub fn circle(c: P, r: f32) -> Self { Self::capsule(c, [r, r]) }
    pub fn card(c: P, h: P, r: f32, n: f32) -> Self { Self { c, h, r: r.min(h[0]).min(h[1]), n, pad: [0.0; 2] } }
}

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Group {
    pub lo: P, pub hi: P, pub first: u32, pub count: u32,
    pub k: f32,
    pub frost: f32,
    pub glow: [f32; 4],
    pub tint: [f32; 4],
    pub lift: f32,
    pub shadow: f32,
    pub lens: f32,
    pub show: f32,
}
impl Default for Group {
    fn default() -> Self { Self { lens: 1.0, show: 1.0, shadow: 1.0, frost: 0.3, ..Zeroable::zeroed() } }
}

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct IconRaw { c: P, size: f32, blur: f32, first: u32, count: u32, width: f32, opacity: f32, ink: [f32; 4], group: u32, fill: u32, pad: [u32; 2] }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct LabelRaw { lo: P, hi: P, uv0: P, uv1: P, ink: [f32; 4], blur: f32, opacity: f32, group: u32, px: f32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct Solid { pub c: P, pub h: P, pub color: [f32; 4], pub r: f32, pub soft: f32, pad: P }
impl Solid {
    pub fn new(c: P, h: P, r: f32, color: [f32; 4]) -> Self { Self { c, h, color, r: r.min(h[0]).min(h[1]), soft: 0.0, pad: [0.0; 2] } }
    pub fn soft(mut self, sigma: f32) -> Self { self.soft = sigma; self }
}

#[derive(Clone, Copy)]
pub struct Look { pub ink: [f32; 4], pub blur: f32, pub opacity: f32, pub group: u32 }
impl Default for Look { fn default() -> Self { Self { ink: AUTO, blur: 0.0, opacity: 1.0, group: NO_GROUP } } }
struct Text { s: String, at: P, size: f32, centered: bool, look: Look }

#[derive(Default)]
pub struct Draw {
    shapes: Vec<Shape>, groups: Vec<Group>, segs: Vec<[f32; 4]>, icons: Vec<IconRaw>,
    pub under: Vec<Solid>,
    pub over: Vec<Solid>,
    texts: Vec<Text>,
}
impl Draw {
    pub fn group_count(&self) -> usize { self.groups.len() }
    pub fn mark(&self) -> [usize; 3] { [self.shapes.len(), self.groups.len(), self.icons.len()] }
    pub fn veil(&mut self, from: [usize; 3], a: f32, by: P) {
        for s in &mut self.shapes[from[0]..] { s.c[0] += by[0]; s.c[1] += by[1] }
        for g in &mut self.groups[from[1]..] { g.lo[0] += by[0]; g.hi[0] += by[0]; g.lo[1] += by[1]; g.hi[1] += by[1]; g.show *= a; g.shadow *= a }
        for i in &mut self.icons[from[2]..] { i.c[0] += by[0]; i.c[1] += by[1]; i.opacity *= a }
    }
    pub fn glass(&mut self, mut g: Group, shapes: &[Shape]) -> u32 {
        g.first = self.shapes.len() as u32;
        g.count = shapes.len() as u32;
        g.lo = [f32::MAX; 2];
        g.hi = [f32::MIN; 2];
        for s in shapes { for a in 0..2 {
            g.lo[a] = g.lo[a].min(s.c[a] - s.h[a] - 1.0 - g.k * 0.25);
            g.hi[a] = g.hi[a].max(s.c[a] + s.h[a] + 1.0 + g.k * 0.25);
        } }
        self.shapes.extend_from_slice(shapes);
        self.groups.push(g);
        self.groups.len() as u32 - 1
    }
    pub fn icon(&mut self, g: Glyph, c: P, size: f32, width: f32, look: Look) {
        if look.opacity < 0.004 { return; }
        let segs = g.segments();
        self.icons.push(IconRaw { c, size, blur: look.blur, first: self.segs.len() as u32, count: segs.len() as u32, width,
            opacity: look.opacity, ink: look.ink, group: look.group, fill: g.filled() as u32, pad: [0; 2] });
        self.segs.extend(segs);
    }
    pub fn text(&mut self, s: &str, at: P, size: f32, centered: bool, look: Look) {
        self.texts.push(Text { s: s.into(), at, size, centered, look });
    }
}

const ATLAS: u32 = 1024;
const ATLAS_LEVELS: u32 = 5;
struct Entry { x: u32, y: u32, w: u32, h: u32, ink: f32 }

struct Buf { raw: wgpu::Buffer, cap: u64 }

pub struct Renderer {
    device: wgpu::Device, queue: wgpu::Queue,
    size: [u32; 2], scale: f32, levels: u32,
    pub light: P,
    scene: wgpu::Texture, atlas: wgpu::Texture, sampler: wgpu::Sampler,
    data_layout: wgpu::BindGroupLayout, tex_layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer, bufs: Vec<Buf>, data: wgpu::BindGroup,
    full: wgpu::BindGroup, mips: Vec<(wgpu::BindGroup, wgpu::TextureView)>,
    blit: wgpu::RenderPipeline, down: wgpu::RenderPipeline, shadow: wgpu::RenderPipeline, solid_under: wgpu::RenderPipeline,
    glass: wgpu::RenderPipeline, icon: wgpu::RenderPipeline, label: wgpu::RenderPipeline, solid_over: wgpu::RenderPipeline,
    font: fontdue::Font, entries: HashMap<(String, u32), Entry>, cursor: [u32; 3],
}

pub const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Renderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, target: wgpu::TextureFormat, size: [u32; 2], scale: f32, font: &[u8]) -> Self {
        assert!(target.remove_srgb_suffix() == target, "glass blends in encoded space: use the Unorm variant of {target:?}");
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()) });
        let vis = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let buf = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: vis, count: None,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None } };
        let mut entries = vec![buf(0, wgpu::BufferBindingType::Uniform)];
        entries.extend((1..=6).map(|i| buf(i, wgpu::BufferBindingType::Storage { read_only: true })));
        let data_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("glass data"), entries: &entries });
        let tex = |binding| wgpu::BindGroupLayoutEntry { binding, visibility: vis, count: None, ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false } };
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("glass textures"), entries: &[
            tex(0),
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: vis, count: None, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering) },
            tex(2),
        ] });
        let draw_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&data_layout)], immediate_size: 0 });
        let read_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&data_layout), Some(&tex_layout)], immediate_size: 0 });
        let pipe = |layout, vs, fs, format, blend: bool| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs), layout: Some(layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None,
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(fs), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: blend.then_some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })] }),
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear, ..Default::default() });
        let atlas = device.create_texture(&wgpu::TextureDescriptor { label: Some("labels"),
            size: wgpu::Extent3d { width: ATLAS, height: ATLAS, depth_or_array_layers: 1 }, mip_level_count: ATLAS_LEVELS, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("frame"), size: size_of::<Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bufs: Vec<Buf> = (0..6).map(|_| Self::buffer(device, 4096)).collect();
        let data = Self::bind_data(device, &data_layout, &uniform, &bufs);
        let (scene, levels, full, mips) = Self::targets(device, &tex_layout, &sampler, &atlas, size);
        Self {
            blit: pipe(&read_layout, "vs_full", "fs_blit", target, false),
            down: pipe(&read_layout, "vs_full", "fs_down", SCENE_FORMAT, false),
            shadow: pipe(&draw_layout, "vs_shadow", "fs_shadow", SCENE_FORMAT, true),
            solid_under: pipe(&draw_layout, "vs_solid", "fs_solid", SCENE_FORMAT, true),
            glass: pipe(&read_layout, "vs_glass", "fs_glass", target, true),
            icon: pipe(&read_layout, "vs_icon", "fs_icon", target, true),
            label: pipe(&read_layout, "vs_label", "fs_label", target, true),
            solid_over: pipe(&draw_layout, "vs_solid", "fs_solid", target, true),
            font: fontdue::Font::from_bytes(font, Default::default()).expect("font"),
            device: device.clone(), queue: queue.clone(), size, scale, levels, light: [-0.26, -0.966],
            scene, atlas, sampler, data_layout, tex_layout, uniform, bufs, data, full, mips, entries: HashMap::new(), cursor: [0; 3],
        }
    }

    pub fn resize(&mut self, size: [u32; 2], scale: f32) {
        (self.scene, self.levels, self.full, self.mips) = Self::targets(&self.device, &self.tex_layout, &self.sampler, &self.atlas, size);
        (self.size, self.scale) = (size, scale);
    }

    pub fn scene_view(&self) -> wgpu::TextureView {
        self.scene.create_view(&wgpu::TextureViewDescriptor { mip_level_count: Some(1), ..Default::default() })
    }
    pub fn write_scene(&self, rgba: &[u8]) { Self::write(&self.queue, &self.scene, 0, [0, 0], self.size, 4, rgba); }

    pub fn render(&mut self, enc: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, d: &Draw) {
        let labels = self.layout_text(d);
        let solids: Vec<Solid> = d.under.iter().chain(&d.over).copied().collect();
        let frame = Frame { size: [self.size[0] as f32, self.size[1] as f32], scale: self.scale, levels: self.levels as f32, light: self.light, pad: [0.0; 2] };
        self.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&frame));
        let raw: [&[u8]; 6] = [bytemuck::cast_slice(&d.shapes), bytemuck::cast_slice(&d.groups), bytemuck::cast_slice(&d.segs),
            bytemuck::cast_slice(&d.icons), bytemuck::cast_slice(&labels), bytemuck::cast_slice(&solids)];
        let mut grown = false;
        for (b, r) in self.bufs.iter_mut().zip(raw) {
            if r.len() as u64 > b.cap { *b = Self::buffer(&self.device, (r.len() as u64).next_power_of_two()); grown = true; }
            if !r.is_empty() { self.queue.write_buffer(&b.raw, 0, r); }
        }
        if grown { self.data = Self::bind_data(&self.device, &self.data_layout, &self.uniform, &self.bufs); }
        let (ng, nu, ns) = (d.groups.len() as u32, d.under.len() as u32, solids.len() as u32);

        {
            let view = self.scene_view();
            let mut p = Self::pass(enc, &view, wgpu::LoadOp::Load);
            p.set_bind_group(0, &self.data, &[]);
            p.set_pipeline(&self.solid_under); p.draw(0..4, 0..nu);
            p.set_pipeline(&self.shadow); p.draw(0..4, 0..ng);
        }
        for (src, dst) in &self.mips {
            let mut p = Self::pass(enc, dst, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            p.set_bind_group(0, &self.data, &[]); p.set_bind_group(1, src, &[]);
            p.set_pipeline(&self.down); p.draw(0..4, 0..1);
        }
        let mut p = Self::pass(enc, target, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
        p.set_bind_group(0, &self.data, &[]); p.set_bind_group(1, &self.full, &[]);
        p.set_pipeline(&self.blit); p.draw(0..4, 0..1);
        p.set_pipeline(&self.glass); p.draw(0..4, 0..ng);
        p.set_pipeline(&self.solid_over); p.draw(0..4, nu..ns);
        p.set_pipeline(&self.icon); p.draw(0..4, 0..d.icons.len() as u32);
        p.set_pipeline(&self.label); p.draw(0..4, 0..labels.len() as u32);
    }

    fn pass<'a>(enc: &'a mut wgpu::CommandEncoder, view: &'a wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> wgpu::RenderPass<'a> {
        enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None,
                ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })], ..Default::default() })
    }
    fn buffer(device: &wgpu::Device, cap: u64) -> Buf {
        Buf { cap, raw: device.create_buffer(&wgpu::BufferDescriptor { label: None, size: cap,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }) }
    }
    fn bind_data(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, uniform: &wgpu::Buffer, bufs: &[Buf]) -> wgpu::BindGroup {
        let entries: Vec<_> = std::iter::once(uniform).chain(bufs.iter().map(|b| &b.raw)).enumerate()
            .map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect();
        device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
    }
    #[allow(clippy::type_complexity)]
    fn targets(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, sampler: &wgpu::Sampler, atlas: &wgpu::Texture, size: [u32; 2])
        -> (wgpu::Texture, u32, wgpu::BindGroup, Vec<(wgpu::BindGroup, wgpu::TextureView)>) {
        let levels = (32 - size[0].min(size[1]).max(1).leading_zeros()).min(8);
        let scene = device.create_texture(&wgpu::TextureDescriptor { label: Some("scene"),
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: levels, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: SCENE_FORMAT, view_formats: &[], texture_binding_view_dimension: None,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST });
        let atlas = atlas.create_view(&Default::default());
        let group = |view: &wgpu::TextureView| device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&atlas) } ] });
        let level = |l| scene.create_view(&wgpu::TextureViewDescriptor { base_mip_level: l, mip_level_count: Some(1), ..Default::default() });
        let mips = (1..levels).map(|l| (group(&level(l - 1)), level(l))).collect();
        let full = group(&scene.create_view(&Default::default()));
        (scene, levels, full, mips)
    }
    fn write(queue: &wgpu::Queue, tex: &wgpu::Texture, mip: u32, at: [u32; 2], size: [u32; 2], bpp: u32, data: &[u8]) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: tex, mip_level: mip, origin: wgpu::Origin3d { x: at[0], y: at[1], z: 0 }, aspect: wgpu::TextureAspect::All },
            data, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size[0] * bpp), rows_per_image: None },
            wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 });
    }

    fn layout_text(&mut self, d: &Draw) -> Vec<LabelRaw> {
        const PAD: u32 = 16;
        d.texts.iter().map(|t| {
            let px = (t.size * self.scale).round().max(1.0);
            let key = (t.s.clone(), px as u32);
            if !self.entries.contains_key(&key) {
                let e = self.rasterise(&t.s, px, PAD);
                self.entries.insert(key.clone(), e);
            }
            let e = &self.entries[&key];
            let (w, h, a) = (e.w as f32 / self.scale, e.h as f32 / self.scale, ATLAS as f32);
            let pad = PAD as f32 / self.scale;
            let snap = |v: f32| (v * self.scale).round() / self.scale;
            let lo = [snap(if t.centered { t.at[0] - e.ink / self.scale * 0.5 - pad } else { t.at[0] - pad }), snap(t.at[1] - h * 0.5)];
            LabelRaw { lo, hi: [lo[0] + w, lo[1] + h], uv0: [e.x as f32 / a, e.y as f32 / a], uv1: [(e.x + e.w) as f32 / a, (e.y + e.h) as f32 / a],
                ink: t.look.ink, blur: t.look.blur, opacity: t.look.opacity, group: t.look.group, px: self.scale }
        }).collect()
    }
    fn rasterise(&mut self, s: &str, px: f32, pad: u32) -> Entry {
        let up = |v: u32| v.div_ceil(16) * 16;
        let (mut pen, mut prev, mut glyphs) = (0.0f32, None, vec![]);
        for ch in s.chars() {
            if let Some(p) = prev { pen += self.font.horizontal_kern(p, ch, px).unwrap_or(0.0); }
            let (m, bits) = self.font.rasterize(ch, px);
            glyphs.push((pen + m.xmin as f32, m, bits));
            pen += m.advance_width;
            prev = Some(ch);
        }
        let cap = self.font.metrics('H', px).height as f32;
        let (w, h) = (up(pen.ceil() as u32 + 2 * pad), up((px * 1.3) as u32 + 2 * pad));
        assert!(w <= ATLAS, "label too long for the atlas: {s}");
        if self.cursor[0] + w > ATLAS { self.cursor = [0, self.cursor[1] + self.cursor[2], 0]; }
        assert!(self.cursor[1] + h <= ATLAS, "label atlas full: evict or grow it");
        let base = h as f32 * 0.5 + cap * 0.5;
        let mut img = vec![0u8; (w * h) as usize];
        for (x, m, bits) in glyphs {
            let (x, y) = (x.round() as i32 + pad as i32, (base - m.height as f32 - m.ymin as f32).round() as i32);
            for (i, &b) in bits.iter().enumerate() {
                let (px, py) = (x + (i % m.width) as i32, y + (i / m.width) as i32);
                if px >= 0 && py >= 0 && (px as u32) < w && (py as u32) < h { let o = (py as u32 * w + px as u32) as usize; img[o] = img[o].max(b); }
            }
        }
        let e = Entry { x: self.cursor[0], y: self.cursor[1], w, h, ink: pen };
        let (mut w, mut h) = (w, h);
        for mip in 0..ATLAS_LEVELS {
            Self::write(&self.queue, &self.atlas, mip, [e.x >> mip, e.y >> mip], [w, h], 1, &img);
            let (nw, nh) = (w / 2, h / 2);
            img = (0..nw * nh).map(|i| { let (x, y) = ((i % nw) * 2, (i / nw) * 2);
                ((img[(y * w + x) as usize] as u32 + img[(y * w + x + 1) as usize] as u32
                + img[((y + 1) * w + x) as usize] as u32 + img[((y + 1) * w + x + 1) as usize] as u32 + 2) / 4) as u8 }).collect();
            (w, h) = (nw, nh);
        }
        self.cursor[0] += e.w;
        self.cursor[2] = self.cursor[2].max(e.h);
        e
    }
}
