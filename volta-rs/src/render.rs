// The picture, drawn with wgpu. Shapes are sent to the graphics card once, when they are made; a frame only sends where things are.
use crate::cell::Built;
use crate::models::{Inst, Library, Range, V};
use crate::world::{Key, CELL};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec3};
use std::collections::HashMap;
use crate::post::{self, Post};
use crate::bvh::{self, Solid};
use crate::rays::{self, Body, Gather, How, Layouts, Raw, Scene, Shape};
use wgpu::util::DeviceExt;

const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SHADOW: u32 = 2048;
pub const REACH: [f32; 2] = [38.0, 230.0];

/// A corner of what shines through the city: a ribbon along a line (side 1) or a train (2), or a dot (station 5, train 6), where n is the corner.
#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)] pub struct Vein { pub pos: [f32; 3], pub n: [f32; 2], pub side: f32, pub wide: f32, pub along: f32, pub col: u32 }
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)]
struct Globals { vp: [[f32; 4]; 4], inv: [[f32; 4]; 4], shadow: [[[f32; 4]; 4]; 2], cam: [f32; 4], sun: [f32; 4], sunc: [f32; 4], zen: [f32; 4], hor: [f32; 4], glow: [f32; 4], m: [f32; 4], n: [f32; 4], lamps: [[f32; 4]; 32], before: [[f32; 4]; 4], rx: [f32; 4], ry: [f32; 4], rz: [f32; 4], dcam: [f32; 4], dhero: [f32; 4], rt: [f32; 4], size: [f32; 4], air: [f32; 4], moon: [f32; 4], day: [f32; 4], sky: [f32; 4], bolt: [f32; 4], year: [f32; 4], leaf: [[f32; 4]; crate::year::KINDS] }
/// As many of them as one picture may have.
const HALOS: usize = 2048;
/// Light that hangs in the air: where it is, measured from the camera, how far it reaches, its colour.
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)]
pub struct Halo { pub at: [f32; 3], pub size: f32, pub col: [f32; 3], pub soft: f32 }
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)]
pub struct BoxI { pub at: [f32; 3], pub yaw: f32, pub size: [f32; 3], pub kind: f32 }
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)]
pub struct HudV { pub p: [f32; 2], pub uv: [f32; 2], pub col: [f32; 4], /** Half width, half height, corner radius, and what: 0 a letter, 1 filled, 2 and more an outline that wide, less than 0 a shadow that soft. */ pub q: [f32; 4] }

/// A corner of a letter that stands in the world.
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable, Debug)]
pub struct T { pub pos: [f32; 3], pub uv: [f32; 2], pub col: u32 }
struct Words { b: wgpu::Buffer, n: u32, at: wgpu::Buffer, lo: Vec3, hi: Vec3 }

/// How the light falls at one time of day.
#[derive(Clone, Copy)]
pub struct Light { pub sun: Vec3, pub sunc: [f32; 3], pub zen: [f32; 3], pub hor: [f32; 3], pub glow: [f32; 3], pub night: f32, pub fog: f32, pub exposure: f32, pub cloud: f32 }
#[derive(Clone, Copy)]
pub struct Camera { pub pos: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32, pub fov: f32 }
impl Camera { pub fn rot(&self) -> Mat3 { Mat3::from_rotation_y(-self.yaw) * Mat3::from_rotation_x(self.pitch) * Mat3::from_rotation_z(self.roll) } }

/// Copies of the library's shapes for this frame: what is seen, and what throws a shadow near and far.
pub struct Crowd { pub seen: [Vec<Vec<Inst>>; 3] }
impl Crowd {
    pub fn new(n: usize) -> Crowd { Crowd { seen: std::array::from_fn(|_| vec![Vec::new(); n]) } }
    pub fn clear(&mut self) { for l in &mut self.seen { for q in l { q.clear(); } } }
}

struct Mesh { vb: wgpu::Buffer, ib: wgpu::Buffer, n: u32, corners: u32 }
struct CellGpu { ground: Mesh, skin: Mesh, walls: Mesh, coarse: u32, at: wgpu::Buffer, lo: Vec3, hi: Vec3, place: Inst, facts: [Vec<u32>; 2], solid: [Solid; 2], bodies: [Option<Body>; 2], tried: bool }
pub struct MarkGpu { mesh: Mesh, at: wgpu::Buffer, place: Inst, body: Option<Body>, pub lo: Vec3, pub hi: Vec3 }

struct City { solid: wgpu::RenderPipeline, model: wgpu::RenderPipeline, wall: wgpu::RenderPipeline, boxes: wgpu::RenderPipeline, sky: wgpu::RenderPipeline, glow: wgpu::RenderPipeline, text: wgpu::RenderPipeline, vein: [wgpu::RenderPipeline; 2], haze: wgpu::RenderPipeline }
pub struct Gpu {
    pub chart: Option<crate::chart::Chart>,
    pub device: wgpu::Device, pub queue: wgpu::Queue, pub size: [u32; 2], format: wgpu::TextureFormat,
    globals: wgpu::Buffer, bind: wgpu::BindGroup, bind_shadow: wgpu::BindGroup, bind_pass: [wgpu::BindGroup; 2], bind_hud: wgpu::BindGroup,
    /** for a picture that goes straight to the screen, and for one that is developed after */ city: [City; 2], post: Post, bright: bool, hero: Option<Mesh>, hero_at: wgpu::Buffer, hero_cap: [usize; 2], hud: wgpu::RenderPipeline, sh_model: wgpu::RenderPipeline, sh_wall: wgpu::RenderPipeline,
    colour: wgpu::TextureView, depth: wgpu::TextureView, shadow: [wgpu::TextureView; 2],
    lib: Mesh, pub ranges: Vec<Range>, inst: wgpu::Buffer, inst_cap: u64, hudb: wgpu::Buffer, glowb: wgpu::Buffer, zero: wgpu::Buffer,
    cells: HashMap<Key, CellGpu>, pub marks: HashMap<usize, MarkGpu>, town: Option<(wgpu::Buffer, Vec<(Key, u32, u32)>)>, land: Option<(Mesh, Vec<(Option<Key>, u32, u32)>)>,
    /// the scene for the rays, if this card can cast them
    scene: Option<Scene>, lay: Layouts, gather: Option<Gather>, idle: Gather, level: u8, seen_model: wgpu::RenderPipeline, seen_wall: wgpu::RenderPipeline, last: Option<(Mat4, Vec3, Vec3)>, frame: u32, hero_pos: Vec3, pub inspect: bool,
    pub stats: [u32; 2], scratch: Vec<Inst>, words: HashMap<usize, Words>,
    /// 1 below the street, how wet it is, the share of shops that are open, spare
    pub air: [f32; 4],
    /// snow on the ground, leaves on the ground, how dry the grass is, how much it is spring; and the leaves on the trees: see year.rs
    pub year: [f32; 4], pub leaf: [[f32; 4]; crate::year::KINDS],
    /// how hard it blows: see `gust` in alive.rs
    pub wind: f32,
    /// How clearly the lines shine through the city, the lines, and the trains on them.
    pub veil: f32, /** the clouds: how much of the sky, how dark, whether lightning comes down; and the lightning (cloud.wgsl) */ pub sky: [f32; 3], pub bolt: [f32; 4], small: Option<crate::cloud::Small>, cloud: wgpu::RenderPipeline, hud_lay: wgpu::BindGroupLayout, smooth: wgpu::Sampler, veins: Option<(wgpu::Buffer, u32)>, trains: Option<(wgpu::Buffer, u32)>,
    /// How high the street is over somebody on the stairs.
    pub street: f32,
}

fn planes(vp: &Mat4) -> [glam::Vec4; 5] { let r = |i| vp.row(i); [r(3) + r(0), r(3) - r(0), r(3) + r(1), r(3) - r(1), r(3)] }
fn seen(p: &[glam::Vec4; 5], lo: Vec3, hi: Vec3) -> bool { p.iter().all(|q| { let v = Vec3::new(if q.x > 0.0 { hi.x } else { lo.x }, if q.y > 0.0 { hi.y } else { lo.y }, if q.z > 0.0 { hi.z } else { lo.z }); q.truncate().dot(v) + q.w > 0.0 }) }
/// Which spheres the camera sees: pos is measured from the camera.
pub struct View { p: [glam::Vec4; 5] }
impl View { pub fn new(vp: &Mat4) -> View { View { p: planes(vp).map(|q| q / q.truncate().length().max(1e-6)) } } pub fn ball(&self, c: Vec3, r: f32) -> bool { self.p.iter().all(|q| q.truncate().dot(c) + q.w > -r) } }

impl Gpu {
    pub async fn new(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'static>>, format: Option<wgpu::TextureFormat>, size: [u32; 2], how: How, solid_shapes: &[usize], lib: &Library, leaf: &[u8], walls: &[u8], people: (&[u8], &[u8]), font: (&[u8], u32)) -> Result<(Gpu, wgpu::Adapter), String> {
        let mut adapter = instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: surface, force_fallback_adapter: false }).await.ok_or("no graphics card that wgpu can use")?;
        // the same card can be offered twice, and only one of the two may know how to cast rays
        let rays = how == How::Card && adapter.get_info().device_type != wgpu::DeviceType::Cpu; // Mesa's processor driver crashes as soon as a ray meets something
        if rays && !adapter.features().contains(rays::FEATURES) { let kind = adapter.get_info().device_type; if let Some(a) = instance.enumerate_adapters(wgpu::Backends::PRIMARY).into_iter().find(|a| a.features().contains(rays::FEATURES) && a.get_info().device_type == kind && surface.is_none_or(|s| a.is_surface_supported(s))) { adapter = a; } }
        let rays = rays && adapter.features().contains(rays::FEATURES); let how = if rays || how == How::Not { how } else { How::Own }; rays::BOXES.store(how == How::Own, std::sync::atomic::Ordering::Relaxed);
        let can = adapter.limits(); let limits = wgpu::Limits { max_buffer_size: can.max_buffer_size.min(1 << 30), max_storage_buffer_binding_size: can.max_storage_buffer_binding_size.min(256 << 20), ..Default::default() };
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor { label: Some("volta"), required_features: if rays { rays::FEATURES } else { wgpu::Features::empty() }, required_limits: limits, memory_hints: wgpu::MemoryHints::Performance }, None).await.map_err(|e| e.to_string())?;
        let format = format.or_else(|| surface.map(|s| { let f = s.get_capabilities(&adapter).formats; f.iter().copied().find(|q| q.is_srgb()).unwrap_or(f[0]) })).unwrap_or(wgpu::TextureFormat::Rgba8UnormSrgb);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("volta"), source: wgpu::ShaderSource::Wgsl(rays::source(how).into()) });
        let globals = device.create_buffer(&wgpu::BufferDescriptor { label: Some("globals"), size: std::mem::size_of::<Globals>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let shadow_tex = |layers| device.create_texture(&wgpu::TextureDescriptor { label: Some("shadow"), size: wgpu::Extent3d { width: if layers > 1 { SHADOW } else { 1 }, height: if layers > 1 { SHADOW } else { 1 }, depth_or_array_layers: 2 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: DEPTH, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] });
        let (sh, none) = (shadow_tex(2), shadow_tex(1)); // while the shadows are drawn, a blank one is bound in their place
        let array = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let layer = |i| sh.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: i, array_layer_count: Some(1), ..Default::default() });
        let compare = device.create_sampler(&wgpu::SamplerDescriptor { compare: Some(wgpu::CompareFunction::LessEqual), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let leaf = leaf_sheet(&device, &queue, leaf); let wall = wall_sheet(&device, &queue, walls); let tiled = device.create_sampler(&wgpu::SamplerDescriptor { address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat, address_mode_w: wgpu::AddressMode::Repeat, mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::FilterMode::Linear, anisotropy_clamp: 4, ..Default::default() });
        let billows = crate::cloud::block(&device, &queue); let (looks, faces) = people_sheets(&device, &queue, people.0, people.1);
        let fview = font_sheet(&device, &queue, font.0, font.1);
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE; let pic = wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE;
        let tex = |b, s, d| wgpu::BindGroupLayoutEntry { binding: b, visibility: pic, ty: wgpu::BindingType::Texture { sample_type: s, view_dimension: d, multisampled: false }, count: None };
        let sam = |b, t| wgpu::BindGroupLayoutEntry { binding: b, visibility: pic, ty: wgpu::BindingType::Sampler(t), count: None };
        let uni = |b, v| wgpu::BindGroupLayoutEntry { binding: b, visibility: v, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None };
        let float = wgpu::TextureSampleType::Float { filterable: true };
        let layout = |e: &[wgpu::BindGroupLayoutEntry]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: e });
        let main_l = layout(&[uni(0, both), tex(1, wgpu::TextureSampleType::Depth, wgpu::TextureViewDimension::D2Array), sam(2, wgpu::SamplerBindingType::Comparison), tex(3, float, wgpu::TextureViewDimension::D2), sam(4, wgpu::SamplerBindingType::Filtering), tex(5, float, wgpu::TextureViewDimension::D2Array), sam(6, wgpu::SamplerBindingType::Filtering), wgpu::BindGroupLayoutEntry { visibility: both, ..tex(7, float, wgpu::TextureViewDimension::D2) }, tex(8, float, wgpu::TextureViewDimension::D2Array), tex(9, float, wgpu::TextureViewDimension::D3)]);
        let lay = Layouts::new(&device, &module, &main_l, how);
        let pass_l = layout(&[uni(0, wgpu::ShaderStages::VERTEX)]);
        let hud_l = layout(&[tex(0, float, wgpu::TextureViewDimension::D2), sam(1, wgpu::SamplerBindingType::Filtering)]);
        let group = |t: &wgpu::Texture| device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &main_l, entries: &[wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&array(t)) }, wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&compare) }, wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&leaf) }, wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&smooth) }, wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&wall) }, wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&tiled) }, wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&looks) }, wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::TextureView(&faces) }, wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::TextureView(&billows) }] });
        let bind_pass = [0u32, 1].map(|i| { let b = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&[i, 0, 0, 0]), usage: wgpu::BufferUsages::UNIFORM }); device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pass_l, entries: &[wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() }] }) });
        let bind_hud = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &hud_l, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&fview) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&smooth) }] });
        use wgpu::VertexFormat as F;
        let va = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 3 => Unorm8x4, 4 => Unorm16x2]; let mut va = va.to_vec(); va[1].offset = 12; va[2].offset = 16; va[3].offset = 20; va.push(wgpu::VertexAttribute { format: F::Uint8x4, offset: 12, shader_location: 2 });
        let ia = wgpu::vertex_attr_array![8 => Float32x3, 9 => Float32, 10 => Float32x2, 11 => Unorm8x4, 12 => Float32];
        let wa = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Float32x2, 3 => Float32x2, 4 => Unorm8x4, 5 => Uint32];
        let ba = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32]; let ha = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4]; let ga = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32]; let ta = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Unorm8x4];
        let vl = |stride: usize, inst: bool, a| wgpu::VertexBufferLayout { array_stride: stride as u64, step_mode: if inst { wgpu::VertexStepMode::Instance } else { wgpu::VertexStepMode::Vertex }, attributes: a };
        let (v, i, w, b, h) = (vl(24, false, &va), vl(32, true, &ia), vl(40, false, &wa), vl(32, true, &ba), vl(48, false, &ha));
        let pipe_to = |vs: &str, fs: Option<&str>, buf: &[wgpu::VertexBufferLayout], kind: u8, format: wgpu::TextureFormat| {
            let l: Vec<&wgpu::BindGroupLayout> = match kind { 1 => vec![&main_l, &pass_l], 3 => vec![&hud_l], 4 => vec![&main_l], 5 | 9 => vec![&main_l, &hud_l], 7 | 8 => vec![&main_l], _ => vec![&main_l, &lay.gi] };
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &l, push_constant_ranges: &[] });
            let target = [Some(wgpu::ColorTargetState { format: if kind == 4 { wgpu::TextureFormat::Rgba32Uint } else { format }, blend: match kind { 3 | 5 | 7 => Some(wgpu::BlendState::ALPHA_BLENDING), 6 => { let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add }; Some(wgpu::BlendState { color: one, alpha: one }) } 9 => Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), _ => None }, write_mask: wgpu::ColorWrites::ALL })];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some(vs), layout: Some(&pl), vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), buffers: buf, compilation_options: Default::default() },
                fragment: fs.map(|f| wgpu::FragmentState { module: &module, entry_point: Some(f), targets: if kind == 1 { &[] } else { &target }, compilation_options: Default::default() }), primitive: Default::default(),
                depth_stencil: (kind != 3 && kind != 8).then(|| wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: kind != 2 && kind < 5, depth_compare: if kind == 1 { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::GreaterEqual }, stencil: Default::default(), bias: if kind == 1 { wgpu::DepthBiasState { constant: 2, slope_scale: 2.2, clamp: 0.0 } } else { Default::default() } }),
                multisample: wgpu::MultisampleState { count: if kind == 1 || kind == 3 || kind == 4 || kind == 8 { 1 } else { 4 }, ..Default::default() }, multiview: None, cache: None })
        };
        let pipe = |vs: &str, fs: Option<&str>, buf: &[wgpu::VertexBufferLayout], kind: u8| pipe_to(vs, fs, buf, kind, format);
        let xa = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x3, 3 => Unorm8x4]; let city = [format, post::FORMAT].map(|f| City { solid: pipe_to("vs_model", Some("fs_solid"), &[v.clone(), i.clone()], 0, f), model: pipe_to("vs_model", Some("fs_model"), &[v.clone(), i.clone()], 0, f), wall: pipe_to("vs_wall", Some("fs_wall"), &[w.clone(), i.clone()], 0, f), boxes: pipe_to("vs_box", Some("fs_box"), &[b.clone()], 0, f), sky: pipe_to("vs_sky", Some("fs_sky"), &[], 2, f), glow: pipe_to("vs_halo", Some("fs_halo"), &[vl(32, true, &ga)], 6, f), vein: [pipe_to("vs_vein", Some("fs_vein"), &[vl(36, false, &xa)], 7, f), pipe_to("vs_veil", Some("fs_veil"), &[], 7, f)], haze: pipe_to("vs_haze", Some("fs_haze"), &[], 9, f), text: pipe_to("vs_text", Some("fs_text"), &[vl(24, false, &ta), i.clone()], 5, f) });
        let cloud = pipe_to("vs_sky", Some("fs_cloud"), &[], 8, post::FORMAT); let hud = pipe("vs_hud", Some("fs_hud"), &[h], 3);
        let (seen_model, seen_wall) = (pipe("vs_seen_model", Some("fs_seen"), &[v.clone(), i.clone()], 4), pipe("vs_seen_wall", Some("fs_seen"), &[w.clone(), i.clone()], 4));
        let (sh_model, sh_wall) = (pipe("vs_shadow_model", Some("fs_shadow"), &[v, i.clone()], 1), pipe("vs_shadow_wall", None, &[w, i], 1));
        let (bind, bind_shadow) = (group(&sh), group(&none));
        let (colour, depth) = targets(&device, format, size);
        let inst_cap = 1 << 21; let dynamic = |size, u| device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: u | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let zero = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&origin([0.0; 3])), usage: wgpu::BufferUsages::VERTEX });
        let lib_mesh = mesh(&device, &lib.v, &lib.i); let mut scene = (how != How::Not).then(|| Scene::new(&device, how));
        if let Some(s) = &mut scene { let own = s.own(); let made: Vec<(crate::models::Range, u32, Vec<u32>, Option<Solid>)> = spread(solid_shapes, |&m| { let r = lib.mesh[m]; let i = &lib.i[r.io as usize..(r.io + r.n) as usize]; let n = i.iter().max().map_or(0, |n| n + 1); let mut f = Vec::new(); rays::facts(&lib.v[r.vo as usize..(r.vo + n) as usize], i, &mut f); let k = own.then(|| bvh::solid(|k| lib.v[(r.vo + k) as usize].pos, i)); (r, n, f, k) });
            if own { for (m, (_, _, f, k)) in solid_shapes.iter().zip(made) { s.wait(*m, f, k.unwrap_or_default()); } } else { for (ids, part) in solid_shapes.chunks(64).zip(made.chunks(64)) { let l: Vec<Raw> = part.iter().map(|(r, n, f, k)| (Shape { vb: &lib_mesh.vb, ib: &lib_mesh.ib, stride: 24, r: *r, corners: *n }, &f[..], false, k.as_ref())).collect(); for (m, b) in ids.iter().zip(s.build(&device, &queue, &l)) { if let Some(b) = b { s.lib.insert(*m, b); } } } } }
        Ok((Gpu { globals, bind, bind_shadow, bind_pass, bind_hud, city, post: Post::new(&device, format), bright: false, hero: None, hero_at: dynamic(32, wgpu::BufferUsages::VERTEX), hero_cap: [0; 2], hud, sh_model, sh_wall, colour, depth, shadow: [layer(0), layer(1)], lib: lib_mesh, ranges: lib.mesh.clone(), inst: dynamic(inst_cap, wgpu::BufferUsages::VERTEX), inst_cap, hudb: dynamic(1 << 22, wgpu::BufferUsages::VERTEX), glowb: dynamic(HALOS as u64 * 32, wgpu::BufferUsages::VERTEX), zero, cells: HashMap::new(), marks: HashMap::new(), town: None, land: None, chart: None, idle: Gather::new(&device, &lay, scene.as_ref(), [1, 1], 1), scene, lay, gather: None, level: 0, seen_model, seen_wall, last: None, frame: 0, hero_pos: Vec3::ZERO, inspect: false, stats: [0; 2], scratch: Vec::new(), words: HashMap::new(), air: [0.0, 0.0, 1.0, 0.0], wind: 0.5, year: [0.0; 4], leaf: [[1.0, 0.0, 0.0, 0.0]; crate::year::KINDS], street: 0.0, veil: 0.0, sky: [0.3, 0.0, 0.0], bolt: [0.0; 4], small: None, cloud, hud_lay: hud_l, smooth, veins: None, trains: None, device, queue, size, format }, adapter))
    }
    pub fn format(&self) -> wgpu::TextureFormat { self.format }
    pub fn resize(&mut self, size: [u32; 2]) { self.size = size; self.gather = None; self.last = None; (self.colour, self.depth) = targets(&self.device, if self.bright { post::FORMAT } else { self.format }, size); }
    pub fn set_town(&mut self, b: &[BoxI], runs: Vec<(Key, u32, u32)>) { self.town = Some((self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("town"), contents: bytemuck::cast_slice(b), usage: wgpu::BufferUsages::VERTEX }), runs)); }
    pub fn set_land(&mut self, v: &[V], i: &[u32], runs: Vec<(Option<Key>, u32, u32)>) { self.land = Some((mesh(&self.device, v, i), runs)); }
    pub fn add_cell(&mut self, b: &mut Built) {
        let at = [b.key.0 as f32 * CELL, 0.0, b.key.1 as f32 * CELL];
        let c = CellGpu { ground: mesh(&self.device, &b.ground.0, &b.ground.1), skin: mesh(&self.device, &b.skin.0, &b.skin.1), walls: mesh(&self.device, &b.walls.0, &b.walls.1), coarse: b.walls.1.len() as u32 - b.fine, at: self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&origin(at)), usage: wgpu::BufferUsages::VERTEX }), lo: Vec3::new(at[0] - 30.0, b.y[0] - 4.0, at[2] - 30.0), hi: Vec3::new(at[0] + CELL + 30.0, b.y[1] + 1.0, at[2] + CELL + 30.0), place: origin(at), facts: if self.scene.is_some() { std::mem::take(&mut b.facts) } else { Default::default() }, solid: if self.scene.is_some() { std::mem::take(&mut b.trees) } else { Default::default() }, bodies: [None, None], tried: false };
        self.cells.insert(b.key, c);
    }
    /// The rider's own bike: its joints are bent on the processor, so it is sent anew every frame. Give no corners to leave it out.
    pub fn set_hero(&mut self, v: &[V], i: &[u32], at: [f32; 3]) {
        if v.is_empty() { if let Some(h) = &mut self.hero { h.n = 0; } return; }
        if v.len() > self.hero_cap[0] || i.len() > self.hero_cap[1] { self.hero_cap = [v.len() * 3 / 2, i.len() * 3 / 2]; let b = |size: usize, u| self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("hero"), size: size as u64, usage: u | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); self.hero = Some(Mesh { vb: b(self.hero_cap[0] * 24, wgpu::BufferUsages::VERTEX), ib: b(self.hero_cap[1] * 4, wgpu::BufferUsages::INDEX), n: 0, corners: 0 }); }
        let h = self.hero.as_mut().unwrap(); h.n = i.len() as u32; self.queue.write_buffer(&h.vb, 0, bytemuck::cast_slice(v)); self.queue.write_buffer(&h.ib, 0, bytemuck::cast_slice(i)); self.queue.write_buffer(&self.hero_at, 0, bytemuck::bytes_of(&Inst { phase: -1.0, ..origin(at) })); self.hero_pos = Vec3::from(at);
    }
    pub fn drop_cell(&mut self, k: &Key) { if let (Some(c), Some(s)) = (self.cells.remove(k), &mut self.scene) { for b in c.bodies.into_iter().flatten() { s.drop_body(b); } } }
    pub fn drop_mark(&mut self, i: usize) -> bool { let Some(m) = self.marks.remove(&i) else { return false }; if let (Some(b), Some(s)) = (m.body, &mut self.scene) { s.drop_body(b); } true }
    /// Writes other corners over those of a model; there must be as many as before.
    pub fn recut(&self, m: usize, v: &[V]) { self.queue.write_buffer(&self.lib.vb, self.ranges[m].vo as u64 * 24, bytemuck::cast_slice(v)); }
    pub fn add_mark(&mut self, id: usize, lib: &Library, at: [f32; 3]) { self.shape(id, lib, at, true); }
    /// The same for what no ray ever meets.
    pub fn add_shape(&mut self, id: usize, lib: &Library, at: [f32; 3]) { self.shape(id, lib, at, false); }
    fn shape(&mut self, id: usize, lib: &Library, at: [f32; 3], cast: bool) {
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN); for v in &lib.v { let p = Vec3::from(v.pos) + Vec3::from(at); lo = lo.min(p); hi = hi.max(p); }
        let mesh = mesh(&self.device, &lib.v, &lib.i); let body = self.scene.as_mut().filter(|_| cast).and_then(|s| { let mut f = Vec::new(); rays::facts(&lib.v, &lib.i, &mut f); let k = s.own().then(|| bvh::solid(|k| lib.v[k as usize].pos, &lib.i)); s.build(&self.device, &self.queue, &[(whole(&mesh, 24, mesh.n), &f, false, k.as_ref())]).pop().flatten() });
        self.marks.insert(id, MarkGpu { mesh, place: origin(at), body, at: self.place_at(at), lo, hi });
    }
    fn place_at(&self, at: [f32; 3]) -> wgpu::Buffer { self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&origin(at)), usage: wgpu::BufferUsages::VERTEX }) }
    pub fn add_words(&mut self, id: usize, t: &[T], at: [f32; 3]) { if t.is_empty() { return; } let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN); for v in t { let p = Vec3::from(v.pos) + Vec3::from(at); lo = lo.min(p); hi = hi.max(p); } let b = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("words"), contents: bytemuck::cast_slice(t), usage: wgpu::BufferUsages::VERTEX }); let at = self.place_at(at); self.words.insert(id, Words { b, n: t.len() as u32, at, lo, hi }); }
    pub fn has_veins(&self) -> bool { self.veins.is_some() }
    pub fn set_veins(&mut self, l: &[Vein]) { self.veins = Some((self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("lines"), contents: bytemuck::cast_slice(l), usage: wgpu::BufferUsages::VERTEX }), l.len() as u32)); }
    pub fn set_live(&mut self, l: &[Vein]) { let d = bytemuck::cast_slice(l); if let Some((b, n)) = self.trains.as_mut().filter(|b| b.0.size() >= d.len() as u64) { self.queue.write_buffer(b, 0, d); *n = l.len() as u32; return; } let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("trains"), size: d.len() as u64 * 3 / 2 / 4 * 4 + 4096, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); self.queue.write_buffer(&b, 0, d); self.trains = Some((b, l.len() as u32)); }
    pub fn drop_words(&mut self, id: usize) { self.words.remove(&id); }
    pub fn projection(&self, c: &Camera) -> Mat4 { Mat4::perspective_infinite_reverse_rh(c.fov.to_radians(), self.size[0] as f32 / self.size[1].max(1) as f32, 0.08) * Mat4::from_mat3(c.rot().transpose()) }

    /// Whether light is traced with rays, or only looked for in the picture.
    pub fn casts(&self) -> bool { self.scene.is_some() }
    /// Sees to the small pictures, and makes one more cell near by ready for the rays.
    fn prepare(&mut self, c: &Camera, level: u8) {
        if level != self.level { self.level = level; self.gather = None; self.last = None; } if level > 0 && self.gather.is_none() { self.gather = Some(Gather::new(&self.device, &self.lay, self.scene.as_ref(), self.size, if level > 1 { 2 } else { 3 } + self.scene.as_ref().is_some_and(|s| s.own()) as u32)); self.last = None; }
        let Some(s) = self.scene.as_mut().filter(|_| level > 0) else { return }; let far = |q: &CellGpu| (c.pos.x - c.pos.x.clamp(q.lo.x, q.hi.x)).hypot(c.pos.z - c.pos.z.clamp(q.lo.z, q.hi.z));
        let next = self.cells.iter().filter(|(_, q)| !q.tried && far(q) < 280.0).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(k, _)| *k); if let Some(q) = next.and_then(|k| self.cells.get_mut(&k)) { q.tried = true; let l = [(whole(&q.ground, 24, q.ground.n), &q.facts[0][..], false, Some(&q.solid[0])), (whole(&q.walls, 40, q.coarse), &q.facts[1][..], true, Some(&q.solid[1]))]; let mut b = s.build(&self.device, &self.queue, &l); q.bodies = [b.remove(0), b.remove(0)]; }
        for q in self.cells.values_mut() { if q.tried && far(q) > 480.0 { q.tried = false; for b in &mut q.bodies { if let Some(b) = b.take() { s.drop_body(b); } } } }
    }
    pub fn draw(&mut self, to: &wgpu::TextureView, c: &Camera, l: &Light, crowd: &Crowd, lamps: &[[f32; 3]], hud: &[HudV], halos: &[Halo], moon: [[f32; 3]; 2], time: f32, met: &[(usize, Inst, u8)], level: u8) {
        let deep = self.air[0] > 0.5; if deep { self.last = None; } else { self.prepare(c, level); } let bright = self.level > 2; if bright != self.bright { self.bright = bright; self.post.rest(); (self.colour, self.depth) = targets(&self.device, if bright { post::FORMAT } else { self.format }, self.size); } let now = (self.frame & 1) as usize; let cut = 540.0;
        let airy = !deep && self.level > 1; if airy { let k = if bright { 2 } else { 3 }; let s = self.size.map(|v| (v / k).max(1)); if self.small.as_ref().is_none_or(|q| q.size != s) { self.small = Some(crate::cloud::Small::new(&self.device, &self.hud_lay, &self.smooth, s)); } } else { self.small = None; }
        let vp = self.projection(c); let sun = l.sun.normalize(); let right = sun.cross(Vec3::Y).normalize(); let up = right.cross(sun); let look = Mat3::from_cols(right, up, sun).transpose(); let f = c.rot() * Vec3::NEG_Z;
        let shadow = [0, 1].map(|k| { let half = REACH[k]; let ahead = Vec3::new(f.x, 0.0, f.z).normalize_or_zero() * half * 0.72; let texel = 2.0 * half as f64 / SHADOW as f64;
            let w = |a: Vec3| { let p = c.pos + ahead; a.x as f64 * p.x as f64 + a.y as f64 * p.y as f64 + a.z as f64 * p.z as f64 }; let snap = |a: Vec3| { let v = w(a); ((v / texel).round() * texel - v) as f32 }; let mid = ahead + right * snap(right) + up * snap(up);
            let deep = 420.0; Mat4::from_cols_array(&[1.0 / half, 0.0, 0.0, 0.0, 0.0, 1.0 / half, 0.0, 0.0, 0.0, 0.0, -0.5 / deep, 0.0, 0.0, 0.0, 0.5, 1.0]) * Mat4::from_mat3(look) * Mat4::from_translation(-mid) });
        let v4 = |v: [f32; 3], w: f32| [v[0], v[1], v[2], w]; let mut lp = [[0.0; 4]; 32]; for (a, b) in lp.iter_mut().zip(lamps) { *a = [b[0] - c.pos.x, b[1] - c.pos.y, b[2] - c.pos.z, 0.0]; }
        let (rot, tan) = (c.rot(), (c.fov.to_radians() / 2.0).tan()); let from = self.hero_pos - c.pos; let way = |v: Vec3, k: f32, w: f32| v4((v * k).to_array(), w); let (vp0, cam0, hero0) = self.last.unwrap_or((vp, c.pos, self.hero_pos)); let (dc, dh) = (c.pos - cam0, self.hero_pos - hero0); let known = self.last.is_some() && dc.length() < 30.0; self.last = Some((vp, c.pos, self.hero_pos));
        self.queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&Globals { vp: vp.to_cols_array_2d(), inv: vp.inverse().to_cols_array_2d(), shadow: shadow.map(|m| m.to_cols_array_2d()), cam: v4(c.pos.to_array(), if self.veil > 0.0 { self.veil } else { self.street }), sun: v4(sun.to_array(), 0.0), sunc: v4(l.sunc, 0.0), zen: v4(l.zen, 0.0), hor: v4(l.hor, 0.0), glow: v4(l.glow, 0.0), m: [time, l.night, l.fog, l.exposure], n: [lamps.len().min(32) as f32, l.cloud, REACH[0], REACH[1]], lamps: lp, before: vp0.to_cols_array_2d(), rx: way(rot.x_axis, tan * self.size[0] as f32 / self.size[1].max(1) as f32, from.x), ry: way(rot.y_axis, tan, from.y), rz: way(-rot.z_axis, 1.0, from.z), dcam: v4(dc.to_array(), (self.frame % 4096) as f32), dhero: v4(if dh.length() < 5.0 { dh.to_array() } else { [0.0; 3] }, known as u8 as f32), air: self.air, moon: v4(moon[0], 0.0), day: v4(moon[1], 0.0), sky: [self.sky[0], self.sky[1], airy as u8 as f32, self.sky[2]], bolt: self.bolt, year: self.year, leaf: self.leaf, rt: [if deep { 0.0 } else { self.level as f32 }, if self.level > 1 { 3.0 } else { 2.0 }, 48.0, self.inspect as u8 as f32], size: [self.size[0] as f32, self.size[1] as f32, bright as u8 as f32, self.wind] }));
        // where everything stands, in one list
        self.scratch.clear(); let mut runs: [Vec<(usize, u32, u32)>; 3] = Default::default();
        for (k, run) in runs.iter_mut().enumerate() { for (m, q) in crowd.seen[k].iter().enumerate() { if q.is_empty() { continue; } let a = self.scratch.len() as u32; self.scratch.extend_from_slice(q); run.push((m, a, a + q.len() as u32)); } }
        let need = (self.scratch.len() * 32) as u64; if need > self.inst_cap { self.inst_cap = need.next_power_of_two(); self.inst = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: self.inst_cap, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); }
        self.queue.write_buffer(&self.inst, 0, bytemuck::cast_slice(&self.scratch)); let hud = &hud[..hud.len().min((1 << 22) / 48 / 3 * 3)]; self.queue.write_buffer(&self.hudb, 0, bytemuck::cast_slice(hud));
        let halos = &halos[..halos.len().min(HALOS)]; self.queue.write_buffer(&self.glowb, 0, bytemuck::cast_slice(halos)); let mut enc = self.device.create_command_encoder(&Default::default()); let mut stats = [0u32; 2];
        if let Some(s) = self.scene.as_mut().filter(|_| self.level > 0 && !deep) { // what the rays can meet: the city near by, and the things the game names
            s.clear(); for q in self.cells.values() { for b in q.bodies.iter().flatten() { s.put(b, &q.place, c.pos, 1); } } for m in self.marks.values() { if let Some(b) = &m.body { s.put(b, &m.place, c.pos, 1); } } for (m, i, mask) in met { s.put_lib(&self.queue, *m, i, c.pos, *mask); } s.finish(&self.queue, &mut enc);
        }
        for k in 0..2 {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("shadow"), color_attachments: &[], depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.shadow[k], depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }), timestamp_writes: None, occlusion_query_set: None });
            p.set_bind_group(0, &self.bind_shadow, &[]); p.set_bind_group(1, &self.bind_pass[k], &[]); let m = shadow[k]; let s = [m.row(3) + m.row(0), m.row(3) - m.row(0), m.row(3) + m.row(1), m.row(3) - m.row(1), m.row(3)];
            p.set_pipeline(&self.sh_wall); for q in self.cells.values() { if deep || q.coarse == 0 || !seen(&s, q.lo - c.pos, q.hi - c.pos) { continue; } p.set_vertex_buffer(0, q.walls.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(q.walls.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..q.coarse, 0, 0..1); }
            p.set_pipeline(&self.sh_model); for (_, q) in self.marks.iter().filter(|m| !deep || *m.0 >= 1 << 40) { if !seen(&s, q.lo - c.pos, q.hi - c.pos) { continue; } p.set_vertex_buffer(0, q.mesh.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(q.mesh.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..q.mesh.n, 0, 0..1); }
            if let Some(h) = self.hero.as_ref().filter(|h| h.n > 0) { p.set_vertex_buffer(0, h.vb.slice(..)); p.set_vertex_buffer(1, self.hero_at.slice(..)); p.set_index_buffer(h.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..h.n, 0, 0..1); }
            p.set_vertex_buffer(0, self.lib.vb.slice(..)); p.set_vertex_buffer(1, self.inst.slice(..)); p.set_index_buffer(self.lib.ib.slice(..), wgpu::IndexFormat::Uint32); for &(m, a, b) in &runs[k + 1] { let r = self.ranges[m]; p.draw_indexed(r.io..r.io + r.n, r.vo as i32, a..b); }
        }
        if let Some(g) = self.gather.as_ref().filter(|_| !deep) {
            { let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("seen"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &g.seen[now], resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })], depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &g.depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }), timestamp_writes: None, occlusion_query_set: None });
            p.set_bind_group(0, &self.bind, &[]); let s = planes(&vp); let near: Vec<&CellGpu> = self.cells.values().filter(|q| seen(&s, q.lo - c.pos, q.hi - c.pos) && c.pos.clamp(q.lo, q.hi).distance(c.pos) < cut).collect();
            p.set_pipeline(&self.seen_wall); for q in &near { if q.coarse == 0 { continue; } p.set_vertex_buffer(0, q.walls.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(q.walls.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..if c.pos.clamp(q.lo, q.hi).distance(c.pos) < 120.0 { q.walls.n } else { q.coarse }, 0, 0..1); }
            p.set_pipeline(&self.seen_model); for (_, q) in self.marks.iter().filter(|m| !deep || *m.0 >= 1 << 40) { if !seen(&s, q.lo - c.pos, q.hi - c.pos) { continue; } p.set_vertex_buffer(0, q.mesh.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(q.mesh.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..q.mesh.n, 0, 0..1); }
            if let Some(h) = self.hero.as_ref().filter(|h| h.n > 0) { p.set_vertex_buffer(0, h.vb.slice(..)); p.set_vertex_buffer(1, self.hero_at.slice(..)); p.set_index_buffer(h.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..h.n, 0, 0..1); }
            p.set_vertex_buffer(0, self.lib.vb.slice(..)); p.set_vertex_buffer(1, self.inst.slice(..)); p.set_index_buffer(self.lib.ib.slice(..), wgpu::IndexFormat::Uint32); for &(m, a, b) in &runs[0] { let r = self.ranges[m]; p.draw_indexed(r.io..r.io + r.n, r.vo as i32, a..b); }
            for q in &near { for m in [&q.ground, &q.skin] { if m.n == 0 { continue; } p.set_vertex_buffer(0, m.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..m.n, 0, 0..1); } } }
            g.run(&mut enc, &self.lay, &self.bind, now);
        }
        if let Some(s) = &self.small { let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("clouds"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &s.view, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None }); p.set_pipeline(&self.cloud); p.set_bind_group(0, &self.bind, &[]); p.draw(0..3, 0..1); }
        let on = &self.city[bright as usize]; {
            let clear = wgpu::Color::BLACK; let to = if bright { self.post.target(&self.device, self.size) } else { to };
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("city"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &self.colour, resolve_target: Some(to), ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Discard } })], depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }), timestamp_writes: None, occlusion_query_set: None });
            p.set_bind_group(0, &self.bind, &[]); p.set_bind_group(1, &self.gather.as_ref().unwrap_or(&self.idle).read[now], &[]); let s = planes(&vp); let mut near: Vec<(f32, &CellGpu)> = self.cells.values().filter(|q| !deep && seen(&s, q.lo - c.pos, q.hi - c.pos)).map(|q| (c.pos.clamp(q.lo, q.hi).distance(c.pos), q)).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut tri = |n: u32| { stats[0] += 1; stats[1] += n / 3; };
            p.set_pipeline(&on.wall); for (d, q) in &near { let n = if *d < 260.0 { q.walls.n } else { q.coarse }; if n == 0 { continue; } p.set_vertex_buffer(0, q.walls.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(q.walls.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..n, 0, 0..1); tri(n); }
            p.set_pipeline(&on.model); for (_, q) in self.marks.iter().filter(|m| !deep || *m.0 >= 1 << 40) { if !seen(&s, q.lo - c.pos, q.hi - c.pos) { continue; } p.set_vertex_buffer(0, q.mesh.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(q.mesh.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..q.mesh.n, 0, 0..1); tri(q.mesh.n); }
            if let Some(h) = self.hero.as_ref().filter(|h| h.n > 0) { p.set_vertex_buffer(0, h.vb.slice(..)); p.set_vertex_buffer(1, self.hero_at.slice(..)); p.set_index_buffer(h.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..h.n, 0, 0..1); }
            p.set_vertex_buffer(0, self.lib.vb.slice(..)); p.set_vertex_buffer(1, self.inst.slice(..)); p.set_index_buffer(self.lib.ib.slice(..), wgpu::IndexFormat::Uint32); for &(m, a, b) in &runs[0] { let r = self.ranges[m]; p.draw_indexed(r.io..r.io + r.n, r.vo as i32, a..b); tri(r.n * (b - a)); }
            p.set_pipeline(&on.solid); for (_, q) in &near { for m in [&q.skin, &q.ground] { if m.n == 0 { continue; } p.set_vertex_buffer(0, m.vb.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32); p.draw_indexed(0..m.n, 0, 0..1); tri(m.n); } }
            let square = |k: &Key| { let lo = Vec3::new(k.0 as f32 * CELL, -20.0, k.1 as f32 * CELL); (lo - c.pos, lo + Vec3::new(CELL, 620.0, CELL) - c.pos) };
            if let Some((b, runs)) = self.town.as_ref().filter(|_| !deep) { p.set_pipeline(&on.boxes); p.set_vertex_buffer(0, b.slice(..)); for (k, a, e) in runs { let (lo, hi) = square(k); if self.cells.contains_key(k) || !seen(&s, lo, hi) { continue; } p.draw(0..30, *a..*e); tri((e - a) * 30); } }
            if let Some((m, runs)) = self.land.as_ref().filter(|_| !deep) { p.set_pipeline(&on.solid); p.set_vertex_buffer(0, m.vb.slice(..)); p.set_vertex_buffer(1, self.zero.slice(..)); p.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32); for (k, a, e) in runs { if let Some(k) = k { let (lo, hi) = square(k); if self.cells.contains_key(k) || !seen(&s, lo, hi) { continue; } } p.draw_indexed(*a..*e, 0, 0..1); tri(e - a); } }
            if !deep { p.set_pipeline(&on.sky); p.draw(0..3, 0..1); if let Some(s) = &self.small { p.set_pipeline(&on.haze); p.set_bind_group(1, &s.read, &[]); p.draw(0..3, 0..1); p.set_bind_group(1, &self.gather.as_ref().unwrap_or(&self.idle).read[now], &[]); } }
            if self.veil > 0.0 { p.set_pipeline(&on.vein[1]); p.draw(0..3, 0..1); p.set_pipeline(&on.vein[0]); for (b, n) in [&self.veins, &self.trains].into_iter().flatten() { if *n > 0 { p.set_vertex_buffer(0, b.slice(..)); p.draw(0..*n, 0..1); stats[0] += 1; } } }
            if !halos.is_empty() { p.set_pipeline(&on.glow); p.set_vertex_buffer(0, self.glowb.slice(..)); p.draw(0..6, 0..halos.len() as u32); }
            p.set_pipeline(&on.text); p.set_bind_group(1, &self.bind_hud, &[]); for (id, q) in &self.words { if deep && *id >= 1 << 52 || !seen(&s, q.lo - c.pos, q.hi - c.pos) || c.pos.clamp(q.lo, q.hi).distance(c.pos) > 110.0 { continue; } p.set_vertex_buffer(0, q.b.slice(..)); p.set_vertex_buffer(1, q.at.slice(..)); p.draw(0..q.n, 0..1); stats[0] += 1; }
        }
        if bright { // what is above the horizon and before the camera throws rays
            let e = l.sun.normalize(); let q = vp * e.extend(0.0); let there = q.w > 0.02; let at = if there { [q.x / q.w * 0.5 + 0.5, 0.5 - q.y / q.w * 0.5] } else { [0.5; 2] }; let off = (at[0] - 0.5).abs().max((at[1] - 0.5).abs()); let clear = (1.0 - (l.cloud - 0.55) * 2.6).clamp(0.0, 1.0) * (1.0 - l.night * 1.6).clamp(0.0, 1.0); let rays = if there && !deep { (1.0 - (off - 0.5) / 0.55).clamp(0.0, 1.0) * clear * (0.16 + 0.34 * (1.0 - e.y).clamp(0.0, 1.0)) } else { 0.0 };
            self.post.run(&self.device, &mut enc, to, &post::Look { sun: at, rays, glow: 0.075 + 0.010 * l.night, col: l.sunc.map(|v| v * l.exposure), night: if deep { 1.0 } else { let k = ((l.night - 0.1) / 0.7).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }, time, rain: self.air[1] });
        }
        if let Some(c) = &self.chart { c.ready(&self.queue, self.size); }
        if !hud.is_empty() { let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("hud"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None }); if let Some(c) = &self.chart { c.draw(&mut p, self.town.as_ref().map(|t| (&t.0, &t.1[..])), self.size); } p.set_pipeline(&self.hud); p.set_bind_group(0, &self.bind_hud, &[]); p.set_vertex_buffer(0, self.hudb.slice(..)); p.draw(0..hud.len() as u32, 0..1); }
        self.queue.submit([enc.finish()]); self.stats = stats; self.frame += 1;
    }

    /// A picture to draw on instead of a window, and its dots.
    pub fn canvas(&self) -> wgpu::Texture { self.device.create_texture(&wgpu::TextureDescriptor { label: Some("canvas"), size: wgpu::Extent3d { width: self.size[0], height: self.size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: self.format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] }) }
    pub fn save(&self, t: &wgpu::Texture, path: &str) -> Result<(), String> {
        let [w, h] = self.size; let row = (w * 4).div_ceil(256) * 256; let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false }); let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size()); self.queue.submit([e.finish()]); b.slice(..).map_async(wgpu::MapMode::Read, |_| {}); self.device.poll(wgpu::Maintain::Wait);
        let d = b.slice(..).get_mapped_range(); let mut out = Vec::with_capacity((w * h * 3) as usize); for y in 0..h { for q in d[(y * row) as usize..(y * row + w * 4) as usize].chunks_exact(4) { out.extend_from_slice(&q[..3]); } }
        let mut p = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).map_err(|e| e.to_string())?), w, h); p.set_color(png::ColorType::Rgb); p.set_compression(png::Compression::Fast); p.write_header().and_then(|mut q| q.write_image_data(&out)).map_err(|e| e.to_string())
    }
}
/// The letters with smaller copies, for signs that are read from afar.
fn font_sheet(d: &wgpu::Device, q: &wgpu::Queue, full: &[u8], size: u32) -> wgpu::TextureView {
    let mut all = full.to_vec(); let (mut last, mut n, mut mips) = (full.to_vec(), size as usize, 1); while mips < 5 { let k = n / 2; let mut b = vec![0u8; k * k]; for y in 0..k { for x in 0..k { b[y * k + x] = ((last[2 * y * n + 2 * x] as u32 + last[2 * y * n + 2 * x + 1] as u32 + last[(2 * y + 1) * n + 2 * x] as u32 + last[(2 * y + 1) * n + 2 * x + 1] as u32) / 4) as u8; } } all.extend(&b); last = b; n = k; mips += 1; }
    d.create_texture_with_data(q, &wgpu::TextureDescriptor { label: Some("font"), size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 }, mip_level_count: mips, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::R8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }, wgpu::util::TextureDataOrder::LayerMajor, &all).create_view(&Default::default())
}
fn origin(at: [f32; 3]) -> Inst { Inst { pos: at, yaw: 0.0, sx: 1.0, sy: 1.0, tint: !0, phase: 0.0 } }
fn mesh<T: Pod>(d: &wgpu::Device, v: &[T], i: &[u32]) -> Mesh { let extra = if d.features().contains(rays::FEATURES) { wgpu::BufferUsages::BLAS_INPUT } else { wgpu::BufferUsages::empty() }; let b = |c: &[u8], u| if c.is_empty() { d.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4, usage: u, mapped_at_creation: false }) } else { d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: c, usage: u }) }; Mesh { vb: b(bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | extra), ib: b(bytemuck::cast_slice(i), wgpu::BufferUsages::INDEX | extra), n: i.len() as u32, corners: v.len() as u32 } }
/// Does the same to each of a list on all cores; answers in order.
pub fn spread<T: Sync, R: Send>(l: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> { let n = std::thread::available_parallelism().map_or(2, |n| n.get()); let next = std::sync::atomic::AtomicUsize::new(0); let mut out: Vec<(usize, R)> = std::thread::scope(|s| { let t: Vec<_> = (0..n).map(|_| s.spawn(|| { let mut o = Vec::new(); loop { let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(q) = l.get(k) else { return o }; o.push((k, f(q))); } })).collect(); t.into_iter().flat_map(|t| t.join().unwrap()).collect() }); out.sort_by_key(|q| q.0); out.into_iter().map(|q| q.1).collect() }
fn whole(m: &Mesh, stride: u64, n: u32) -> Shape<'_> { Shape { vb: &m.vb, ib: &m.ib, stride, r: Range { n, ..Default::default() }, corners: m.corners } }
fn targets(d: &wgpu::Device, format: wgpu::TextureFormat, size: [u32; 2]) -> (wgpu::TextureView, wgpu::TextureView) { let t = |f| d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 4, dimension: wgpu::TextureDimension::D2, format: f, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] }).create_view(&Default::default()); (t(format), t(DEPTH)) }
/// What everybody can wear, a row each, and the pictures of faces and clothes with their smaller copies.
fn people_sheets(d: &wgpu::Device, q: &wgpu::Queue, looks: &[u8], full: &[u8]) -> (wgpu::TextureView, wgpu::TextureView) {
    let side = 1024usize; let one = side * side * 4; let n = full.len() / one; let halve = |a: &[u8], w: usize| -> Vec<u8> { let h = w / 2; let mut b = vec![0u8; h * h * 4]; for y in 0..h { for x in 0..h { let p = |i: usize, j: usize| &a[((y * 2 + j) * w + x * 2 + i) * 4..][..4]; let l = [p(0, 0), p(1, 0), p(0, 1), p(1, 1)]; let on = l.iter().filter(|c| c[3] > 0).count() as u32; let o = &mut b[(y * h + x) * 4..][..4]; for k in 0..4 { let s: u32 = l.iter().filter(|c| on == 0 || c[3] > 0).map(|c| c[k] as u32).sum(); let m = if on == 0 { 4 } else { on }; o[k] = ((s + m / 2) / m) as u8; } if on < 2 { o[3] = 0; } } } b };
    let all: Vec<Vec<u8>> = std::thread::scope(|t| full.chunks_exact(one).map(|l| t.spawn(move || { let mut out = l.to_vec(); let mut last = halve(l, side); let mut w = side / 2; loop { out.extend(&last); if w == 8 { return out; } last = halve(&last, w); w /= 2; } })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    let make = |label, w: usize, h: usize, n: usize, mips, format, data: &[u8]| d.create_texture_with_data(q, &wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: n as u32 }, mip_level_count: mips, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }, wgpu::util::TextureDataOrder::LayerMajor, data);
    (make("looks", crate::wardrobe::COLOURS, looks.len() / 4 / crate::wardrobe::COLOURS, 1, 1, wgpu::TextureFormat::Rgba8Unorm, looks).create_view(&Default::default()), make("people", side, side, n, 8, wgpu::TextureFormat::Rgba8UnormSrgb, &all.concat()).create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }))
}
/// Brick, stone, wear and grass, each with its smaller copies.
fn wall_sheet(d: &wgpu::Device, q: &wgpu::Queue, full: &[u8]) -> wgpu::TextureView {
    let (w0, h0) = (1024usize, 512usize); let mut all = Vec::new(); for l in full.chunks_exact(w0 * h0 * 4) { let (mut w, mut h) = (w0, h0); let mut last = l.to_vec(); all.extend(&last); while h > 1 { let (nw, nh) = (w / 2, h / 2); let mut b = vec![0u8; nw * nh * 4]; for y in 0..nh { for x in 0..nw { for k in 0..4 { let g = |i: usize, j: usize| last[((y * 2 + j) * w + x * 2 + i) * 4 + k] as u32; b[(y * nw + x) * 4 + k] = ((g(0, 0) + g(1, 0) + g(0, 1) + g(1, 1) + 2) / 4) as u8; } } } all.extend(&b); last = b; (w, h) = (nw, nh); } }
    d.create_texture_with_data(q, &wgpu::TextureDescriptor { label: Some("walls"), size: wgpu::Extent3d { width: 1024, height: 512, depth_or_array_layers: 4 }, mip_level_count: 10, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }, wgpu::util::TextureDataOrder::LayerMajor, &all).create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}
/// The leaf sheet with its smaller copies. Averaging alone would let far crowns melt away, so every copy keeps as much leaf as the full picture.
fn leaf_sheet(d: &wgpu::Device, q: &wgpu::Queue, full: &[u8]) -> wgpu::TextureView {
    let (mut w, mut h) = (1024usize, 2560usize); let share = |a: &[u8], t: f32| a.chunks_exact(4).filter(|p| p[3] as f32 >= t).count() as f32 / (a.len() / 4) as f32; let want = share(full, 92.0); let mut all = full.to_vec(); let mut last = full.to_vec(); let mut mips = 1;
    while w > 8 { let (nw, nh) = (w / 2, h / 2); let mut b = vec![0u8; nw * nh * 4]; for y in 0..nh { for x in 0..nw { let mut s = [0u32; 4]; for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let p = &last[((y * 2 + j) * w + x * 2 + i) * 4..][..4]; for k in 0..3 { s[k] += p[k] as u32 * p[3] as u32; } s[3] += p[3] as u32; } let o = (y * nw + x) * 4; for k in 0..3 { b[o + k] = s[k].checked_div(s[3]).unwrap_or(0) as u8; } b[o + 3] = (s[3] / 4) as u8; } }
        let mut out = b.clone(); let (mut lo, mut hi) = (8.0f32, 250.0f32); for _ in 0..8 { let t = (lo + hi) / 2.0; if share(&b, t) > want { lo = t; } else { hi = t; } } for p in out.chunks_exact_mut(4) { p[3] = (p[3] as f32 * 92.0 / lo).min(255.0) as u8; } all.extend(&out); last = b; (w, h) = (nw, nh); mips += 1; }
    d.create_texture_with_data(q, &wgpu::TextureDescriptor { label: Some("leaves"), size: wgpu::Extent3d { width: 1024, height: 2560, depth_or_array_layers: 1 }, mip_level_count: mips, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8UnormSrgb, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }, wgpu::util::TextureDataOrder::LayerMajor, &all).create_view(&Default::default())
}
