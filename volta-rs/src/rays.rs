// What the rays need: the shapes as the graphics card likes to search them, what each triangle is made of, and the small pictures in
// which the light is gathered (src/rays.wgsl). Cards that cannot cast rays keep the small pictures and look for light in those alone.
use crate::bvh::{Four, Solid};
use crate::models::{nm, Inst, Range, V};
use glam::Vec3;
use std::collections::HashMap;

pub const FEATURES: wgpu::Features = wgpu::Features::EXPERIMENTAL_RAY_QUERY.union(wgpu::Features::EXPERIMENTAL_RAY_TRACING_ACCELERATION_STRUCTURE);
const MOST: usize = 8192; // things the rays can meet in one frame

/// Who finds what a ray meets: nobody, the card's own circuits, or the shader by itself, walking the boxes of bvh.rs.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum How { Not, Card, Own }
/// Whether the cells being built should bring their boxes along. True until the card is known.
pub static BOXES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// The shader for this card: the passages that are not for it are left out. RT: with rays, HW: by the card, SW: by itself, SS: without rays.
pub fn source(how: How) -> String {
    let mut out = String::from(concat!(include_str!("tone.wgsl"), include_str!("shader.wgsl"), include_str!("cloud.wgsl"))); let mut skip: Vec<&str> = Vec::new(); let out_of = |t: &str| match t { "RT" => how == How::Not, "SS" => how != How::Not, "HW" => how != How::Card, "SW" => how != How::Own, _ => false };
    for l in include_str!("rays.wgsl").lines() { let t = l.trim(); if let Some(n) = t.strip_prefix("//").and_then(|t| t.strip_suffix('{')).filter(|n| n.len() == 2) { if out_of(n) { skip.push(n); } } else if let Some(n) = t.strip_prefix("//}") { skip.retain(|q| *q != n); } else if skip.is_empty() { out.push_str(l); out.push('\n'); } } out
}

/// Two numbers for every triangle of an ordinary shape: its colour, and its own normal with the material.
pub fn facts(v: &[V], i: &[u32], out: &mut Vec<u32>) {
    for t in i.chunks_exact(3) { let q = [0, 1, 2].map(|k| &v[t[k] as usize]); let p = q.map(|q| Vec3::from(q.pos)); let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero(); let own = [0, 8, 16].map(|s| (q[0].nm >> s) as u8 as i8 as f32); if n == Vec3::ZERO { n = Vec3::Y; } if n.dot(Vec3::from(own)) < 0.0 { n = -n; }
        if q[0].nm >> 24 == 30 { let c = match q[0].col & 255 { 0 | 1 => [0.42, 0.27, 0.19], 2 => [0.06, 0.04, 0.03], 5 => [0.09, 0.10, 0.14], _ => [0.30, 0.29, 0.30] }; out.extend([crate::models::rgba(c, 1.0), nm(n.to_array(), 0)]); continue; }
        out.push((0..4).map(|k| (q.iter().map(|q| q.col >> (k * 8) & 255).sum::<u32>() / 3) << (k * 8)).sum()); out.push(nm(n.to_array(), q[0].nm >> 24)); }
}
/// Eight numbers for every triangle of a wall, enough to draw its windows again: see `meet`.
pub fn wall_facts(v: &[crate::cell::W], i: &[u32], out: &mut Vec<u32>) {
    for t in i.chunks_exact(3) { let q = [0, 1, 2].map(|k| &v[t[k] as usize]); let (mut a, mut b) = (q[0], q[1]); for (x, y) in [(1, 2), (0, 2)] { if (q[x].uv[0] - q[y].uv[0]).abs() > (a.uv[0] - b.uv[0]).abs() { (a, b) = (q[x], q[y]); } }
        let du = b.uv[0] - a.uv[0]; let d = if du.abs() > 1e-4 { [(b.pos[0] - a.pos[0]) / du, (b.pos[2] - a.pos[2]) / du] } else { [1.0, 0.0] }; let s = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16 as u16 as u32;
        out.extend([(a.pos[1] - a.uv[1]).to_bits(), (a.uv[0] - a.pos[0] * d[0] - a.pos[2] * d[1]).to_bits(), s(d[0]) | s(d[1]) << 16, a.size[0].to_bits(), a.size[1].to_bits(), a.col, a.par, a.nm]); }
}

/// Free places in the buffer of facts.
struct Room { free: Vec<(u32, u32)> }
impl Room {
    fn take(&mut self, n: u32) -> Option<u32> { let i = self.free.iter().position(|f| f.1 >= n)?; let f = &mut self.free[i]; let at = f.0; f.0 += n; f.1 -= n; if f.1 == 0 { self.free.remove(i); } Some(at) }
    fn give(&mut self, at: u32, n: u32) { let i = self.free.partition_point(|f| f.0 < at); self.free.insert(i, (at, n)); if i + 1 < self.free.len() && at + n == self.free[i + 1].0 { self.free[i].1 += self.free[i + 1].1; self.free.remove(i + 1); } if i > 0 && self.free[i - 1].0 + self.free[i - 1].1 == at { self.free[i - 1].1 += self.free[i].1; self.free.remove(i); } }
}
/// One shape that rays can meet. own: where its boxes and triangles lie, and how many fours they are.
pub struct Body { blas: Option<(wgpu::Blas, wgpu::BlasTriangleGeometrySizeDescriptor)>, own: [u32; 3], lo: Vec3, hi: Vec3, at: u32, n: u32, wall: bool, /** the frame in which it last stood about */ last: u32 }
/// Where in the buffers a shape lies.
pub struct Shape<'a> { pub vb: &'a wgpu::Buffer, pub ib: &'a wgpu::Buffer, pub stride: u64, pub r: Range, pub corners: u32 }
/// A shape to be made ready: its place, its facts, whether it is a wall, its boxes if the shader looks by itself.
pub type Raw<'a> = (Shape<'a>, &'a [u32], bool, Option<&'a Solid>);

/// What the shader walks by itself: all shapes in one buffer; in the other three fours for everything that stands about, then boxes round those.
/// The library's shapes wait here until one of them stands near enough, and those not seen for long make room again.
struct Own { waits: HashMap<usize, (Vec<u32>, Solid)>, frame: u32, mesh: wgpu::Buffer, room: Room, tops: wgpu::Buffer, puts: Vec<Four>, boxes: Vec<(Vec3, Vec3)> }
pub struct Scene { tlas: Option<wgpu::TlasPackage>, own: Option<Own>, facts: wgpu::Buffer, bodies: wgpu::Buffer, room: Room, pub lib: HashMap<usize, Body>, list: Vec<[u32; 4]>, used: usize }
impl Scene {
    pub fn new(d: &wgpu::Device, how: How) -> Scene {
        let most = d.limits().max_storage_buffer_binding_size as u64; let words = most.min(if how == How::Own { 96 << 20 } else { 160 << 20 }) / 4; let b = |size, l| d.create_buffer(&wgpu::BufferDescriptor { label: Some(l), size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let tlas = (how == How::Card).then(|| wgpu::TlasPackage::new(d.create_tlas(&wgpu::CreateTlasDescriptor { label: Some("scene"), max_instances: MOST as u32, flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE, update_mode: wgpu::AccelerationStructureUpdateMode::Build })));
        let own = (how == How::Own).then(|| { let fours = most.min(224 << 20) / 16; Own { waits: HashMap::new(), frame: 0, mesh: b(fours * 16, "boxes"), room: Room { free: vec![(0, fours as u32)] }, tops: b(MOST as u64 * 7 * 16, "what stands about"), puts: Vec::new(), boxes: Vec::new() } });
        Scene { tlas, own, facts: b(words * 4, "facts"), bodies: b(MOST as u64 * 16, "bodies"), room: Room { free: vec![(0, words as u32)] }, lib: HashMap::new(), list: Vec::new(), used: 0 }
    }
    /// Whether shapes must bring their boxes.
    pub fn own(&self) -> bool { self.own.is_some() }
    fn body(&mut self, d: &wgpu::Device, q: &wgpu::Queue, (s, facts, wall, solid): &Raw) -> Option<Body> {
        if s.r.n < 3 { return None; } let at = self.room.take(facts.len() as u32)?; let mut out = Body { blas: None, own: [0; 3], lo: Vec3::ZERO, hi: Vec3::ZERO, at, n: facts.len() as u32, wall: *wall, last: 0 };
        if let Some(o) = &mut self.own { let k = solid.filter(|k| !k.four.is_empty()); let Some((k, p)) = k.and_then(|k| Some((k, o.room.take(k.four.len() as u32)?))) else { self.room.give(at, out.n); return None; }; q.write_buffer(&o.mesh, p as u64 * 16, bytemuck::cast_slice(&k.four)); out.own = [p, p + k.tris, k.four.len() as u32]; (out.lo, out.hi) = (k.lo, k.hi); }
        else { let size = wgpu::BlasTriangleGeometrySizeDescriptor { vertex_format: wgpu::VertexFormat::Float32x3, vertex_count: s.corners, index_format: Some(wgpu::IndexFormat::Uint32), index_count: Some(s.r.n), flags: wgpu::AccelerationStructureGeometryFlags::OPAQUE };
            let blas = d.create_blas(&wgpu::CreateBlasDescriptor { label: None, flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE, update_mode: wgpu::AccelerationStructureUpdateMode::Build }, wgpu::BlasGeometrySizeDescriptors::Triangles { descriptors: vec![size.clone()] }); out.blas = Some((blas, size)); }
        q.write_buffer(&self.facts, at as u64 * 4, bytemuck::cast_slice(facts)); Some(out)
    }
    /// Makes shapes ready to be met. Answers in the same order; nothing where there was no room left.
    pub fn build(&mut self, d: &wgpu::Device, q: &wgpu::Queue, l: &[Raw]) -> Vec<Option<Body>> {
        let out: Vec<Option<Body>> = l.iter().map(|r| self.body(d, q, r)).collect();
        let e: Vec<wgpu::BlasBuildEntry> = out.iter().zip(l).filter_map(|(b, (s, ..))| { let (blas, size) = b.as_ref()?.blas.as_ref()?; Some(wgpu::BlasBuildEntry { blas, geometry: wgpu::BlasGeometries::TriangleGeometries(vec![wgpu::BlasTriangleGeometry { size, vertex_buffer: s.vb, first_vertex: s.r.vo, vertex_stride: s.stride, index_buffer: Some(s.ib), first_index: Some(s.r.io), transform_buffer: None, transform_buffer_offset: None }]) }) }).collect();
        if !e.is_empty() { let mut enc = d.create_command_encoder(&Default::default()); enc.build_acceleration_structures(e.iter(), std::iter::empty()); q.submit([enc.finish()]); } out
    }
    /// Keeps a shape of the library until it is needed.
    pub fn wait(&mut self, m: usize, facts: Vec<u32>, solid: Solid) { if let Some(o) = &mut self.own { o.waits.insert(m, (facts, solid)); } }
    fn fetch(&mut self, q: &wgpu::Queue, m: usize) {
        let Some(o) = &mut self.own else { return }; let now = o.frame; if let Some(b) = self.lib.get_mut(&m) { b.last = now; return; } let Some((facts, k)) = o.waits.get(&m) else { return }; let (n, f) = (k.four.len() as u32, facts.len() as u32); if n == 0 { return; }
        for again in [false, true] {
            if again { let old: Vec<usize> = self.lib.iter().filter(|(_, b)| b.last + 240 < now).map(|(k, _)| *k).collect(); for k in old { let b = self.lib.remove(&k).unwrap(); self.room.give(b.at, b.n); o.room.give(b.own[0], b.own[2]); } }
            let Some(p) = o.room.take(n) else { continue }; let Some(at) = self.room.take(f) else { o.room.give(p, n); continue };
            q.write_buffer(&o.mesh, p as u64 * 16, bytemuck::cast_slice(&k.four)); q.write_buffer(&self.facts, at as u64 * 4, bytemuck::cast_slice(facts)); self.lib.insert(m, Body { blas: None, own: [p, p + k.tris, n], lo: k.lo, hi: k.hi, at, n: f, wall: false, last: now }); return;
        }
    }
    pub fn drop_body(&mut self, b: Body) { self.room.give(b.at, b.n); if let Some(o) = &mut self.own { o.room.give(b.own[0], b.own[2]); } }
    pub fn clear(&mut self) { self.list.clear(); if let Some(o) = &mut self.own { o.puts.clear(); o.boxes.clear(); o.frame += 1; } }
    /// Stands a shape in the scene, measured from the camera like everything else.
    pub fn put(&mut self, b: &Body, i: &Inst, cam: Vec3, mask: u8) { place(&mut self.tlas, &mut self.own, &mut self.list, b, i, cam, mask) }
    pub fn put_lib(&mut self, q: &wgpu::Queue, m: usize, i: &Inst, cam: Vec3, mask: u8) { self.fetch(q, m); if let Some(b) = self.lib.get(&m) { place(&mut self.tlas, &mut self.own, &mut self.list, b, i, cam, mask) } }
    pub fn finish(&mut self, q: &wgpu::Queue, e: &mut wgpu::CommandEncoder) {
        let n = self.list.len(); q.write_buffer(&self.bodies, 0, bytemuck::cast_slice(&self.list));
        if let Some(t) = &mut self.tlas { if n < self.used { for i in t.get_mut_slice(n..self.used).into_iter().flatten() { *i = None; } } self.used = n; e.build_acceleration_structures(std::iter::empty(), std::iter::once(&*t)); }
        if let Some(o) = &self.own { // the boxes round everything are new every frame: a millisecond for some thousand things
            let t = crate::bvh::tree(&o.boxes, 1); let mut nodes = t.nodes; if nodes.is_empty() { nodes = vec![[1e30, 1e30, 1e30, f32::from_bits(u32::MAX)], [-1e30, -1e30, -1e30, f32::from_bits(u32::MAX)], [0.0; 4], [0.0; 4]]; }
            let puts: Vec<Four> = t.order.iter().flat_map(|k| { let k = *k as usize; let mut q = [o.puts[k * 3], o.puts[k * 3 + 1], o.puts[k * 3 + 2]]; q[2][2] = f32::from_bits(k as u32); q }).collect(); q.write_buffer(&o.tops, 0, bytemuck::cast_slice(&nodes)); q.write_buffer(&o.tops, MOST as u64 * 4 * 16, bytemuck::cast_slice(&puts)); }
    }
}
fn place(tlas: &mut Option<wgpu::TlasPackage>, own: &mut Option<Own>, list: &mut Vec<[u32; 4]>, b: &Body, i: &Inst, cam: Vec3, mask: u8) {
    let k = list.len(); if k >= MOST { return; } let (s, c) = i.yaw.sin_cos(); let p = [i.pos[0] - cam.x, i.pos[1] - cam.y, i.pos[2] - cam.z];
    if let (Some(t), Some((blas, _))) = (tlas, &b.blas) { t[k] = Some(wgpu::TlasInstance::new(blas, [c * i.sx, 0.0, -s * i.sx, p[0], 0.0, i.sy, 0.0, p[1], s * i.sx, 0.0, c * i.sx, p[2]], k as u32, mask)); }
    if let Some(o) = own { let (sx, sy) = (i.sx.abs().max(1e-4), i.sy.abs().max(1e-4)); let (m, h) = ((b.lo + b.hi) * 0.5, (b.hi - b.lo) * 0.5); let m = Vec3::new((m.x * c - m.z * s) * sx + p[0], m.y * sy + p[1], (m.x * s + m.z * c) * sx + p[2]); let h = Vec3::new((h.x * c.abs() + h.z * s.abs()) * sx, h.y * sy, (h.x * s.abs() + h.z * c.abs()) * sx); o.boxes.push((m - h, m + h)); o.puts.extend([[p[0], p[1], p[2], f32::from_bits(mask as u32)], [c / sx, s / sx, 1.0 / sy, 0.0], [f32::from_bits(b.own[0]), f32::from_bits(b.own[1]), 0.0, 0.0]]); }
    list.push(if b.wall { [b.at | 1 << 31, i.pos[0].to_bits(), i.pos[2].to_bits(), 0] } else { [b.at, i.yaw.to_bits(), i.tint, 0] });
}

/// The small pictures and the work done on them.
pub struct Gather { size: [u32; 2], pub seen: [wgpu::TextureView; 2], pub depth: wgpu::TextureView, trace: [[wgpu::BindGroup; 2]; 2], smooth: Vec<[[wgpu::BindGroup; 2]; 2]>, pub read: [wgpu::BindGroup; 2] }
pub struct Layouts { pub gi: wgpu::BindGroupLayout, pub io: wgpu::BindGroupLayout, trace: wgpu::ComputePipeline, smooth: wgpu::ComputePipeline, adapt: wgpu::ComputePipeline, eye: [wgpu::Buffer; 2], steps: Vec<wgpu::Buffer> }
impl Layouts {
    pub fn new(d: &wgpu::Device, module: &wgpu::ShaderModule, main: &wgpu::BindGroupLayout, how: How) -> Layouts {
        use wgpu::{BindingType as B, ShaderStages as S}; let e = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None }; let both = S::FRAGMENT | S::COMPUTE; let tex = |sample_type| B::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }; let buf = |ty| B::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let mut l = vec![e(0, both, tex(wgpu::TextureSampleType::Float { filterable: false })), e(1, both, tex(wgpu::TextureSampleType::Uint))]; l.push(e(5, S::COMPUTE, buf(wgpu::BufferBindingType::Storage { read_only: false }))); l.push(e(6, S::FRAGMENT, buf(wgpu::BufferBindingType::Uniform))); if how != How::Not { let read: &[u32] = if how == How::Card { l.push(e(2, both, B::AccelerationStructure)); &[3, 4] } else { &[2, 3, 4, 7] }; for &k in read { l.push(e(k, both, buf(wgpu::BufferBindingType::Storage { read_only: true }))); } }
        let gi = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("gathered"), entries: &l });
        let io = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("gathering"), entries: &[e(0, S::COMPUTE, tex(wgpu::TextureSampleType::Uint)), e(1, S::COMPUTE, B::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: wgpu::TextureFormat::Rgba16Float, view_dimension: wgpu::TextureViewDimension::D2 }), e(2, S::COMPUTE, buf(wgpu::BufferBindingType::Uniform))] });
        let lay = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[main, &gi, &io], push_constant_ranges: &[] }); let p = |n| d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(n), layout: Some(&lay), module, entry_point: Some(n), compilation_options: Default::default(), cache: None });
        use wgpu::util::DeviceExt; let steps = [1i32, 2, 4, 8].map(|k| d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&[k, 0, 0, 0]), usage: wgpu::BufferUsages::UNIFORM })).into(); let eye = [wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST].map(|usage| d.create_buffer(&wgpu::BufferDescriptor { label: Some("eye"), size: 16, usage, mapped_at_creation: false })); let (trace, smooth, adapt) = (p("trace"), p("smooth_"), p("adapt")); Layouts { gi, io, trace, smooth, adapt, eye, steps }
    }
}
impl Gather {
    pub fn new(d: &wgpu::Device, l: &Layouts, s: Option<&Scene>, full: [u32; 2], part: u32) -> Gather {
        let size = full.map(|v| v.div_ceil(part).max(1)); let t = |f, u| d.create_texture(&wgpu::TextureDescriptor { label: Some("gather"), size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: f, usage: u, view_formats: &[] }).create_view(&Default::default()); use wgpu::TextureUsages as U;
        let seen = [0, 1].map(|_| t(wgpu::TextureFormat::Rgba32Uint, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING)); let kept = [0, 1].map(|_| t(wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING)); let work = [0, 1].map(|_| t(wgpu::TextureFormat::Rgba16Float, U::STORAGE_BINDING | U::TEXTURE_BINDING));
        fn view(b: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> { wgpu::BindGroupEntry { binding: b, resource: wgpu::BindingResource::TextureView(v) } }
        let gi = |light: &wgpu::TextureView, k: usize| { let mut e = vec![view(0, light), view(1, &seen[k]), wgpu::BindGroupEntry { binding: 5, resource: l.eye[0].as_entire_binding() }, wgpu::BindGroupEntry { binding: 6, resource: l.eye[1].as_entire_binding() }]; if let Some(s) = s { if let Some(t) = &s.tlas { e.push(wgpu::BindGroupEntry { binding: 2, resource: t.as_binding() }); } if let Some(o) = &s.own { e.push(wgpu::BindGroupEntry { binding: 2, resource: o.mesh.as_entire_binding() }); e.push(wgpu::BindGroupEntry { binding: 7, resource: o.tops.as_entire_binding() }); } e.push(wgpu::BindGroupEntry { binding: 3, resource: s.facts.as_entire_binding() }); e.push(wgpu::BindGroupEntry { binding: 4, resource: s.bodies.as_entire_binding() }); } d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &l.gi, entries: &e }) };
        let io = |out: &wgpu::TextureView, k: usize, step: usize| d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &l.io, entries: &[view(0, &seen[1 - k]), view(1, out), wgpu::BindGroupEntry { binding: 2, resource: l.steps[step].as_entire_binding() }] });
        // k: the picture of this frame, the other one is of the last
        let trace = [0, 1].map(|k| [gi(&kept[1 - k], k), io(&kept[k], k, 0)]); let smooth = (0..4).map(|n| [0, 1].map(|k| [gi(if n == 0 { &kept[k] } else { &work[(n + 1) % 2] }, k), io(&work[n % 2], k, n)])).collect(); let read = [0, 1].map(|k| gi(&work[1], k));
        Gather { size, depth: t(wgpu::TextureFormat::Depth32Float, U::RENDER_ATTACHMENT), trace, smooth, read, seen }
    }
    pub fn run(&self, e: &mut wgpu::CommandEncoder, l: &Layouts, main: &wgpu::BindGroup, k: usize) {
        let mut p = e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("gather"), timestamp_writes: None }); let (x, y) = (self.size[0].div_ceil(8), self.size[1].div_ceil(8)); p.set_bind_group(0, main, &[]);
        p.set_pipeline(&l.trace); p.set_bind_group(1, &self.trace[k][0], &[]); p.set_bind_group(2, &self.trace[k][1], &[]); p.dispatch_workgroups(x, y, 1); p.set_pipeline(&l.smooth); for s in &self.smooth { p.set_bind_group(1, &s[k][0], &[]); p.set_bind_group(2, &s[k][1], &[]); p.dispatch_workgroups(x, y, 1); }
        p.set_pipeline(&l.adapt); p.set_bind_group(1, &self.read[k], &[]); p.set_bind_group(2, &self.trace[k][1], &[]); p.dispatch_workgroups(1, 1, 1); drop(p); e.copy_buffer_to_buffer(&l.eye[0], 0, &l.eye[1], 0, 16);
    }
}
