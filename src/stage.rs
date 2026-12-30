//! Everything flat: bubbles, words, Rocks, pictures. Glass comes from the engine; this draws what is under it and over it.
use glass::{Draw, Renderer, SCENE_FORMAT, P};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Debug)] pub struct Quad { pub rect: [f32; 4], pub uv: [f32; 4], pub color: [f32; 4], pub radii: [f32; 4], /// x, y, radius, and how far to draw past the box (1 + softness).
    pub bite: [f32; 4] }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum With { Shape, Pic(u64), Mark(u64), Rock }
/// A list of things to paint, first one lowest.
#[derive(Default)] pub struct Flat(pub Vec<(With, Quad)>);
impl Flat {
    /// Everything since `from` moves by `by` and fades to `a`.
    pub fn veil(&mut self, from: usize, a: f32, by: P) { for (_, q) in &mut self.0[from..] { q.rect[0] += by[0]; q.rect[1] += by[1]; if q.bite[2] > 0. { q.bite[0] += by[0]; q.bite[1] += by[1] } q.color[3] *= a } }
    pub fn shape(&mut self, rect: [f32; 4], radii: [f32; 4], color: [f32; 4], bite: Option<[f32; 3]>) { let b = bite.unwrap_or([0.; 3]); self.0.push((With::Shape, Quad { rect, uv: [0.; 4], color, radii, bite: [b[0], b[1], b[2], 1.] })) }
    pub fn round(&mut self, rect: [f32; 4], r: f32, color: [f32; 4]) { self.shape(rect, [r.min(rect[2] / 2.).min(rect[3] / 2.); 4], color, None) }
    pub fn dot(&mut self, c: P, r: f32, color: [f32; 4]) { self.round([c[0] - r, c[1] - r, r * 2., r * 2.], r, color) }
    pub fn shadow(&mut self, rect: [f32; 4], r: f32, soft: f32, a: f32) { self.0.push((With::Shape, Quad { rect, uv: [0.; 4], color: [0., 0., 0., a], radii: [r; 4], bite: [0., 0., 0., soft + 1.] })) }
    pub fn pic(&mut self, key: u64, rect: [f32; 4], a: f32) { self.part(key, rect, [0., 0., 1., 1.], a, 0.) }
    pub fn part(&mut self, key: u64, rect: [f32; 4], uv: [f32; 4], a: f32, r: f32) { if a > 0.003 { self.0.push((With::Pic(key), Quad { rect, uv, color: [1., 1., 1., a], radii: [r; 4], bite: [0.; 4] })) } }
    /// One of a crowd. `look`: yaw, pitch, left lid, right lid. Any number of them in a row is one draw.
    pub fn ball(&mut self, c: P, r: f32, color: [f32; 4], look: [f32; 4], roll: f32, happy: f32, eyes: f32) { let dark = color[0] * 0.3 + color[1] * 0.59 + color[2] * 0.11; self.0.push((With::Rock, Quad { rect: [c[0] - r, c[1] - r, r * 2., r * 2.], uv: look, color, radii: [roll, happy, eyes, if dark < 0.42 { 0.957 } else { 0.114 }], bite: [0., 0., 0., 1.] })) }
    pub fn mark(&mut self, key: u64, rect: [f32; 4], color: [f32; 4]) { if color[3] > 0.003 { self.0.push((With::Mark(key), Quad { rect, uv: [0., 0., 1., 1.], color, radii: [0.; 4], bite: [0.; 4] })) } }
}
/// One sheet of the screen. A second one sees the first through its glass.
#[derive(Default)] pub struct Layer { pub under: Flat, pub glass: Draw, pub over: Flat }

struct Tex { tex: wgpu::Texture, group: wgpu::BindGroup, size: [u32; 2], seen: u64 }
pub struct Stage { device: wgpu::Device, queue: wgpu::Queue, size: [u32; 2], scale: f32, uni: wgpu::Buffer, ugroup: wgpu::BindGroup, tl: wgpu::BindGroupLayout, samp: wgpu::Sampler, inst: wgpu::Buffer, cap: u64,
    /// Into the scene, then onto the screen.
    pipes: [[wgpu::RenderPipeline; 4]; 2], tex: HashMap<u64, Tex>, frame: u64, pub glass: [Renderer; 2] }
impl Stage {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, target: wgpu::TextureFormat, size: [u32; 2], scale: f32) -> Self {
        let m = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("OUT_DIR"), "/stage.wgsl")).into()) });
        let ul = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, count: None, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None } }] });
        let tl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false } },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, count: None, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering) }] });
        let flat = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&ul)], immediate_size: 0 }); let pic = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&ul), Some(&tl)], immediate_size: 0 });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
        let pipe = |l: &wgpu::PipelineLayout, fs: &str, format| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some(fs), layout: Some(l),
            vertex: wgpu::VertexState { module: &m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(wgpu::VertexBufferLayout { array_stride: size_of::<Quad>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &attrs })] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() }, depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None,
            fragment: Some(wgpu::FragmentState { module: &m, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })] }) });
        let set = |format| [pipe(&flat, "fs_shape", format), pipe(&pic, "fs_pic", format), pipe(&pic, "fs_mark", format), pipe(&flat, "fs_rock", format)];
        let uni = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let ugroup = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &ul, entries: &[wgpu::BindGroupEntry { binding: 0, resource: uni.as_entire_binding() }] });
        let samp = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let font = include_bytes!("../assets/Inter-Regular.otf"); let glass = [Renderer::new(device, queue, target, size, scale, font), Renderer::new(device, queue, target, size, scale, font)];
        // the first sheet can also end in the second one's scene, so there is one format
        assert!(target == SCENE_FORMAT);
        Self { inst: Self::inst(device, 512), cap: 512, pipes: [set(SCENE_FORMAT), set(target)], tex: HashMap::new(), frame: 0, glass, uni, ugroup, tl, samp, device: device.clone(), queue: queue.clone(), size, scale }
    }
    fn inst(d: &wgpu::Device, n: u64) -> wgpu::Buffer { d.create_buffer(&wgpu::BufferDescriptor { label: None, size: n * size_of::<Quad>() as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }) }
    pub fn resize(&mut self, size: [u32; 2], scale: f32) { for g in &mut self.glass { g.resize(size, scale) } (self.size, self.scale) = (size, scale); }
    pub fn has(&mut self, key: u64) -> bool { let f = self.frame; self.tex.get_mut(&key).map(|t| t.seen = f).is_some() }
    /// How big a kept picture is.
    pub fn size_of(&self, key: u64) -> (u32, u32) { self.tex.get(&key).map(|t| (t.size[0], t.size[1])).unwrap_or((1, 1)) }
    /// Everything is drawn again.
    pub fn wipe(&mut self) { self.tex.clear() }
    /// Premultiplied RGBA. The same key and size reuses the texture.
    pub fn put(&mut self, key: u64, w: u32, h: u32, px: &[u8]) {
        if self.tex.get(&key).is_none_or(|t| t.size != [w, h]) {
            let tex = self.device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: SCENE_FORMAT, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None });
            let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.tl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&tex.create_view(&Default::default())) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.samp) }] });
            self.tex.insert(key, Tex { tex, group, size: [w, h], seen: self.frame });
        }
        let t = self.tex.get_mut(&key).unwrap(); t.seen = self.frame;
        self.queue.write_texture(t.tex.as_image_copy(), px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
    }
    pub fn forget(&mut self, key: u64) { self.tex.remove(&key); }
    pub fn render(&mut self, enc: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, layers: &[Layer]) {
        self.frame += 1; let f = self.frame;
        self.queue.write_buffer(&self.uni, 0, bytemuck::cast_slice(&[self.size[0] as f32, self.size[1] as f32, self.scale, 0.]));
        let all: Vec<Quad> = layers.iter().flat_map(|l| l.under.0.iter().chain(&l.over.0)).map(|q| q.1).collect();
        if all.len() as u64 > self.cap { self.cap = (all.len() as u64).next_power_of_two(); self.inst = Self::inst(&self.device, self.cap); } if !all.is_empty() { self.queue.write_buffer(&self.inst, 0, bytemuck::cast_slice(&all)); }
        for l in layers { for (w, _) in l.under.0.iter().chain(&l.over.0) { if let With::Pic(k) | With::Mark(k) = w && let Some(t) = self.tex.get_mut(k) { t.seen = f } } }
        let mut at = 0; let [a, b] = &mut self.glass; let mid = b.scene_view(); let two = layers.len() > 1;
        for (n, l) in layers.iter().enumerate() {
            let (g, to) = if n == 0 { (&mut *a, if two { &mid } else { target }) } else { (&mut *b, target) };
            { let v = g.scene_view(); let mut p = pass(enc, &v, if n == 0 { wgpu::LoadOp::Clear(wgpu::Color::BLACK) } else { wgpu::LoadOp::Load }); play(&mut p, &l.under, &self.pipes[0], &self.ugroup, &self.inst, &self.tex, at); } at += l.under.0.len() as u32;
            g.render(enc, to, &l.glass);
            { let mut p = pass(enc, to, wgpu::LoadOp::Load); play(&mut p, &l.over, &self.pipes[if n == 0 && two { 0 } else { 1 }], &self.ugroup, &self.inst, &self.tex, at); } at += l.over.0.len() as u32;
        }
        if f % 120 == 0 { self.tex.retain(|_, t| f - t.seen < 600) }
    }
}
fn pass<'a>(enc: &'a mut wgpu::CommandEncoder, view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> wgpu::RenderPass<'a> { enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })], ..Default::default() }) }
fn play(p: &mut wgpu::RenderPass, l: &Flat, pipes: &[wgpu::RenderPipeline; 4], u: &wgpu::BindGroup, inst: &wgpu::Buffer, tex: &HashMap<u64, Tex>, at: u32) {
    if l.0.is_empty() { return } p.set_bind_group(0, u, &[]); p.set_vertex_buffer(0, inst.slice(..)); let mut i = 0; let mut last = usize::MAX;
    while i < l.0.len() { let w = l.0[i].0; let mut j = i + 1; while j < l.0.len() && l.0[j].0 == w { j += 1 }
        let (n, ok) = match w { With::Shape => (0, true), With::Rock => (3, true), With::Pic(k) | With::Mark(k) => { let t = tex.get(&k); if let Some(t) = t { p.set_bind_group(1, &t.group, &[]) } (if matches!(w, With::Pic(_)) { 1 } else { 2 }, t.is_some()) } };
        if ok { if n != last { p.set_pipeline(&pipes[n]); last = n } p.draw(0..4, at + i as u32..at + j as u32); } i = j; }
}
