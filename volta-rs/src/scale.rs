// Draws the city with fewer dots than the screen has and makes the whole picture out of several: see scale.wgsl. Here is what it needs to know: how each picture is shifted, and what moved by itself since the last.
use crate::models::Inst;
use crate::post::FORMAT;
use crate::vendor::{Hand, Info, Vendor};
use bytemuck::{Pod, Zeroable};
use glam::{DMat4, Mat4, Vec3};
use std::collections::HashMap;

pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const MOVED: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
/// What is handed to an enlarger of somebody else's.
const GIVEN: [wgpu::TextureFormat; 3] = [FORMAT, wgpu::TextureFormat::R32Float, MOVED];
/// How near the nearest thing may be; the same in `Gpu::projection`.
pub const NEAR: f32 = 0.08;
/// Names and how many times fewer dots are drawn on each side.
pub const MODES: [(&str, f32); 6] = [("off", 0.0), ("whole", 1.0), ("quality", 1.5), ("balanced", 1.7), ("fast", 2.0), ("fastest", 3.0)];

#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)] struct U { size: [f32; 4], jit: [f32; 4], how: [f32; 4], back: [[f32; 4]; 4] }
/// A thing that moved: as it stands now, and where it stood.
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)] pub struct Moved { pub now: Inst, pub at: [f32; 3], pub yaw: f32 }

pub struct Kit { lay: wgpu::BindGroupLayout, sweep: wgpu::RenderPipeline, give: wgpu::RenderPipeline, grow: wgpu::RenderPipeline, /** to light for post.rs, and to the screen */ crisp: [wgpu::RenderPipeline; 2], smooth: wgpu::Sampler, u: wgpu::Buffer, blank: wgpu::TextureView }
impl Kit {
    pub fn new(d: &wgpu::Device, format: wgpu::TextureFormat) -> Kit {
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("scale"), source: wgpu::ShaderSource::Wgsl(include_str!("scale.wgsl").into()) }); let e = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None };
        let tex = |b, s| e(b, wgpu::BindingType::Texture { sample_type: s, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }); let float = wgpu::TextureSampleType::Float { filterable: true };
        let lay = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("scale"), entries: &[e(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }), tex(1, float), tex(2, wgpu::TextureSampleType::Depth), tex(3, float), tex(4, float), tex(5, wgpu::TextureSampleType::Depth), e(6, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))] });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&lay], push_constant_ranges: &[] });
        let pipe = |f: &str, formats: &[wgpu::TextureFormat], deep: bool| d.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some(f), layout: Some(&pl), vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() }, fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(f), targets: &formats.iter().map(|f| Some((*f).into())).collect::<Vec<_>>(), compilation_options: Default::default() }), primitive: Default::default(), depth_stencil: deep.then(|| wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: false, depth_compare: wgpu::CompareFunction::Always, stencil: Default::default(), bias: Default::default() }), multisample: Default::default(), multiview: None, cache: None });
        Kit { sweep: pipe("fs_sweep", &[MOVED], true), give: pipe("fs_give", &GIVEN, false), grow: pipe("fs_grow", &[FORMAT], false), crisp: [pipe("fs_crisp", &[format], false), pipe("fs_crisp", &[FORMAT], false)], smooth: d.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }), u: d.create_buffer(&wgpu::BufferDescriptor { label: Some("scale"), size: std::mem::size_of::<U>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }), blank: picture(d, "blank", [1, 1], FORMAT).1, lay }
    }
}
fn picture(d: &wgpu::Device, label: &str, size: [u32; 2], format: wgpu::TextureFormat) -> (wgpu::Texture, wgpu::TextureView) { let t = d.create_texture(&wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }); let v = t.create_view(&Default::default()); (t, v) }

/// The n-th of the shifts, spread evenly: Halton's numbers, less a half.
fn halton(mut i: u32, base: u32) -> f32 { let (mut f, mut r) = (1.0, 0.0); while i > 0 { f /= base as f32; r += f * (i % base) as f32; i /= base; } r - 0.5 }

pub struct Scale { pub inner: [u32; 2], pub outer: [u32; 2], pub colour: wgpu::TextureView, pub depth: [wgpu::TextureView; 2], pub moved: wgpu::TextureView, /** what was kept: this picture's and the last one's, by turns */ kept: [wgpu::TextureView; 2], bind: [[wgpu::BindGroup; 3]; 2], n: u32, /** the shift, in dots drawn */ pub jit: [f32; 2], jit_was: [f32; 2], last: Option<(Mat4, Vec3)>, /** where everything stood, by model */ stood: HashMap<usize, Vec<Inst>>, back: Mat4, fresh: bool, hand: Option<(Hand, [wgpu::TextureView; 3], [wgpu::BindGroup; 2])> }
impl Scale {
    /// theirs: somebody else's way of enlarging is used.
    pub fn new(d: &wgpu::Device, kit: &Kit, inner: [u32; 2], outer: [u32; 2], theirs: bool) -> Scale {
        let colour = picture(d, "drawn", inner, FORMAT).1; let depth = [0, 1].map(|_| picture(d, "depth", inner, DEPTH).1); let moved = picture(d, "moved", inner, MOVED).1; let kept = [0, 1].map(|_| picture(d, "kept", outer, FORMAT).1);
        let hand = theirs.then(|| { let t = |label, size: [u32; 2], format, usage| d.create_texture(&wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | usage, view_formats: &[] }); Hand { given: GIVEN.map(|f| t("given", inner, f, wgpu::TextureUsages::empty())), got: t("got", outer, FORMAT, wgpu::TextureUsages::STORAGE_BINDING), first: true } });
        let group = |k: usize, col: &wgpu::TextureView, moved: &wgpu::TextureView, old: &wgpu::TextureView| { let v = |b, t| wgpu::BindGroupEntry { binding: b, resource: wgpu::BindingResource::TextureView(t) }; d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("scale"), layout: &kit.lay, entries: &[wgpu::BindGroupEntry { binding: 0, resource: kit.u.as_entire_binding() }, v(1, col), v(2, &depth[k]), v(3, moved), v(4, old), v(5, &depth[1 - k]), wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&kit.smooth) }] }) };
        let bind = [0, 1].map(|k| [group(k, &kit.blank, &kit.blank, &kit.blank), group(k, &colour, &moved, &kept[1 - k]), group(k, &colour, &moved, &kept[k])]); let hand = hand.map(|h| { let v = |t: &wgpu::Texture| t.create_view(&Default::default()); let got = v(&h.got); let b = [0, 1].map(|k| group(k, &kit.blank, &kit.blank, &got)); let g = [v(&h.given[0]), v(&h.given[1]), v(&h.given[2])]; (h, g, b) }); Scale { back: Mat4::IDENTITY, fresh: true, hand, inner, outer, colour, depth, moved, kept, bind, n: 0, jit: [0.0; 2], jit_was: [0.0; 2], last: None, stood: HashMap::new() }
    }
    /// Which of each pair belongs to this picture.
    pub fn turn(&self) -> usize { (self.n & 1) as usize }
    /// Forgets the pictures before: the camera is somewhere else.
    /// The shift for the next picture, as the projection wants it.
    pub fn shift(&mut self) -> [f32; 2] { let r = self.outer[0] as f32 / self.inner[0] as f32; let many = ((8.0 * r * r).ceil() as u32).max(8); let k = self.n % many + 1; self.jit_was = self.jit; self.jit = [halton(k, 2), halton(k, 3)]; [self.jit[0] * 2.0 / self.inner[0] as f32, -self.jit[1] * 2.0 / self.inner[1] as f32] }
    /// The last picture's way of looking and where its camera stood; None at the start and after a leap.
    pub fn before(&self, at: Vec3) -> Option<(Mat4, Vec3)> { self.last.filter(|l| l.1.distance(at) < 30.0) }
    /// vp: this picture's, without the shift.
    pub fn ready(&mut self, q: &wgpu::Queue, kit: &Kit, vp: &Mat4, at: Vec3, sharp: f32) {
        let was = self.before(at); let back = was.map_or(DMat4::IDENTITY, |(v, p)| v.as_dmat4() * DMat4::from_translation((at - p).as_dvec3()) * vp.as_dmat4().inverse()); let f = |a: [u32; 2], b: [u32; 2]| [a[0] as f32, a[1] as f32, b[0] as f32, b[1] as f32];
        q.write_buffer(&kit.u, 0, bytemuck::bytes_of(&U { size: f(self.inner, self.outer), jit: [self.jit[0], self.jit[1], self.jit_was[0], self.jit_was[1]], how: [was.is_some() as u8 as f32, sharp, NEAR, 0.0], back: back.as_mat4().to_cols_array_2d() })); self.back = back.as_mat4(); self.fresh = was.is_none(); self.last = Some((*vp, at));
    }
    /// What stands somewhere else than in the last picture, and where it stood. Things have no names, so each is looked for among those of its shape and colour near by.
    pub fn compare(&mut self, seen: &[Vec<Inst>], out: &mut Vec<Moved>) -> Vec<(usize, u32, u32)> {
        let low = |i: &Inst| i.pos[0]; let d2 = |a: &Inst, b: &Inst| (a.pos[0] - b.pos[0]).powi(2) + (a.pos[1] - b.pos[1]).powi(2) + (a.pos[2] - b.pos[2]).powi(2); let mut runs = Vec::new(); let mut next = HashMap::with_capacity(self.stood.len()); let (mut new, mut gone): (Vec<(usize, Inst)>, Vec<Inst>) = Default::default();
        for (m, l) in seen.iter().enumerate().filter(|q| !q.1.is_empty()) {
            let mut now = l.clone(); now.sort_unstable_by(|a, b| low(a).total_cmp(&low(b))); let a = out.len() as u32; let was = self.stood.remove(&m).unwrap_or_default(); let mut used = vec![false; was.len()]; let mut from = 0;
            for i in &now { while from < was.len() && low(&was[from]) < low(i) - 1.6 { from += 1; } let mut best: Option<(f32, usize)> = None; for (k, w) in was.iter().enumerate().skip(from).take_while(|w| low(w.1) <= low(i) + 1.6) { let d = d2(w, i); if w.tint == i.tint && d < 2.56 && best.is_none_or(|b| d < b.0) { best = Some((d, k)); } }
                match best { Some((d, k)) => { used[k] = true; if d > 0.0 || was[k].yaw != i.yaw { out.push(Moved { now: *i, at: was[k].pos, yaw: was[k].yaw }); } } None => new.push((m, *i)) } }
            gone.extend(was.iter().zip(&used).filter(|q| !q.1).map(|q| *q.0)); let b = out.len() as u32; if b > a { runs.push((m, a, b)); } next.insert(m, now);
        }
        // somebody who walks is another shape at every step: those are looked for among all that is no longer where it was
        gone.extend(self.stood.drain().flat_map(|q| q.1)); gone.sort_unstable_by(|a, b| low(a).total_cmp(&low(b)));
        for (m, i) in new { let from = gone.partition_point(|w| low(w) < low(&i) - 1.6); if let Some(w) = gone[from..].iter().take_while(|w| low(w) <= low(&i) + 1.6).filter(|w| w.tint == i.tint && d2(w, &i) < 2.56).min_by(|a, b| d2(a, &i).total_cmp(&d2(b, &i))) { let a = out.len() as u32; out.push(Moved { now: i, at: w.pos, yaw: w.yaw }); runs.push((m, a, a + 1)); } }
        self.stood = next; runs
    }
    /// The camera's part of the movement; the caller draws what moves by itself in the same pass.
    pub fn sweep<'a>(&'a self, kit: &'a Kit, p: &mut wgpu::RenderPass<'a>) { p.set_pipeline(&kit.sweep); p.set_bind_group(0, &self.bind[self.turn()][0], &[]); p.draw(0..3, 0..1); }
    /// The same with an enlarger of somebody else's, which works between two lists of commands. Gives back why, if it could not.
    pub fn grow_with(&mut self, kit: &Kit, v: &mut Vendor, d: &wgpu::Device, q: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, to: &wgpu::TextureView, light: bool, i: Info) -> Result<(), String> {
        let k = self.turn(); let Some((hand, given, crisp)) = &mut self.hand else { return Err("nothing to hand over".into()) }; let got = hand.got.create_view(&Default::default()); let at = |view| Some(wgpu::RenderPassColorAttachment { view, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } }); let pass = |enc: &mut wgpu::CommandEncoder, a: &[Option<wgpu::RenderPassColorAttachment>], (pipe, bind): (&wgpu::RenderPipeline, &wgpu::BindGroup)| { let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("given"), color_attachments: a, depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None }); p.set_pipeline(pipe); p.set_bind_group(0, bind, &[]); p.draw(0..3, 0..1); };
        if hand.first { enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("got"), color_attachments: &[at(&got)], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None }); } pass(enc, &[at(&given[0]), at(&given[1]), at(&given[2])], (&kit.give, &self.bind[k][1])); q.submit([std::mem::replace(enc, d.create_command_encoder(&Default::default())).finish()]);
        v.grow(hand, &Info { jit: self.jit, inner: self.inner, outer: self.outer, fresh: self.fresh, back: self.back, ..i })?; pass(enc, &[at(to)], (&kit.crisp[light as usize], &crisp[k])); self.n += 1; Ok(())
    }
    /// Puts the picture together. light: what comes out is light for post.rs, not yet a picture for the screen.
    pub fn grow(&mut self, kit: &Kit, enc: &mut wgpu::CommandEncoder, to: &wgpu::TextureView, light: bool) {
        let k = self.turn(); for (pipe, bind, to) in [(&kit.grow, &self.bind[k][1], &self.kept[k]), (&kit.crisp[light as usize], &self.bind[k][2], to)] { let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("scale"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None }); p.set_pipeline(pipe); p.set_bind_group(0, bind, &[]); p.draw(0..3, 0..1); } self.n += 1;
    }
}
