// What cloud.wgsl needs: a block of billows that goes on on every side, and a small picture that the clouds are drawn to before they are laid over the sky.
use wgpu::util::DeviceExt;

const N: usize = 64;
/// A number for a corner of a grid that begins again after `m` cells.
fn corner(x: i32, y: i32, z: i32, m: i32, s: i32) -> f32 { let (x, y, z) = (x.rem_euclid(m), y.rem_euclid(m), z.rem_euclid(m)); crate::world::hash(x + y * 97 + s * 7919, z + s * 131) }
fn waves(p: [f32; 3], m: i32, s: i32) -> f32 {
    let i = p.map(|v| v.floor()); let f = [0, 1, 2].map(|k| p[k] - i[k]); let u = f.map(|v| v * v * v * (v * (v * 6.0 - 15.0) + 10.0)); let i = i.map(|v| v as i32);
    let g = |a: i32, b: i32, c: i32| { let h = corner(i[0] + a, i[1] + b, i[2] + c, m, s) * std::f32::consts::TAU; let w = corner(i[0] + a, i[1] + b, i[2] + c, m, s + 1) * 2.0 - 1.0; let r = (1.0 - w * w).sqrt(); r * h.cos() * (f[0] - a as f32) + r * h.sin() * (f[1] - b as f32) + w * (f[2] - c as f32) };
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let e = |c: i32| l(l(g(0, 0, c), g(1, 0, c), u[0]), l(g(0, 1, c), g(1, 1, c), u[0]), u[1]); l(e(0), e(1), u[2])
}
/// Round lumps: 1 in the middle of each, less towards the next.
fn lumps(p: [f32; 3], m: i32, s: i32) -> f32 {
    let i = p.map(|v| v.floor() as i32); let mut d = 9.0f32; for a in -1..=1 { for b in -1..=1 { for c in -1..=1 { let q = [i[0] + a, i[1] + b, i[2] + c]; let o = [0, 1, 2].map(|k| q[k] as f32 + corner(q[0], q[1], q[2], m, s + k as i32) - p[k]); d = d.min(o[0] * o[0] + o[1] * o[1] + o[2] * o[2]); } } } 1.0 - d.sqrt().min(1.0)
}
/// The block: large billows, and small ones to fray their edges.
fn billows() -> Vec<u8> {
    let layers: Vec<usize> = (0..N).collect(); let raw = crate::render::spread(&layers, |&z| { let mut o = Vec::with_capacity(N * N * 2); for y in 0..N { for x in 0..N { let p = |m: i32| [x, y, z].map(|v| v as f32 / N as f32 * m as f32); let w = waves(p(4), 4, 1) + 0.5 * waves(p(8), 8, 3) + 0.25 * waves(p(16), 16, 5); let l = 0.62 * lumps(p(4), 4, 11) + 0.26 * lumps(p(8), 8, 17) + 0.12 * lumps(p(16), 16, 23); o.push(0.42 * (w * 0.9 + 0.5) + 0.58 * l); o.push(0.6 * lumps(p(6), 6, 31) + 0.28 * lumps(p(12), 12, 37) + 0.12 * lumps(p(24), 24, 41)); } } o }).concat();
    let mut out = vec![0u8; raw.len()]; for k in 0..2 { let mut l: Vec<f32> = raw.iter().skip(k).step_by(2).copied().collect(); l.sort_by(f32::total_cmp); let (a, b) = (l[l.len() / 100], l[l.len() - 1 - l.len() / 100]); for (o, v) in out.iter_mut().zip(&raw).skip(k).step_by(2) { *o = ((v - a) / (b - a) * 255.0).clamp(0.0, 255.0) as u8; } } out
}
pub fn block(d: &wgpu::Device, q: &wgpu::Queue) -> wgpu::TextureView {
    d.create_texture_with_data(q, &wgpu::TextureDescriptor { label: Some("billows"), size: wgpu::Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: N as u32 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D3, format: wgpu::TextureFormat::Rg8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[] }, wgpu::util::TextureDataOrder::LayerMajor, &billows()).create_view(&Default::default())
}
/// The small picture: its size, itself, and how it is read.
pub struct Small { pub size: [u32; 2], pub view: wgpu::TextureView, pub read: wgpu::BindGroup }
impl Small {
    pub fn new(d: &wgpu::Device, lay: &wgpu::BindGroupLayout, smooth: &wgpu::Sampler, size: [u32; 2]) -> Small {
        let view = d.create_texture(&wgpu::TextureDescriptor { label: Some("clouds"), size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: crate::post::FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }).create_view(&Default::default());
        let read = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: lay, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(smooth) }] }); Small { size, view, read }
    }
}
