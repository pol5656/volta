// The last steps of a picture at the level "cinema": see post.wgsl. The city is drawn with as much light as there is, and developed here.
use wgpu::util::DeviceExt;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const STEPS: usize = 6;
pub struct Post { lay: wgpu::BindGroupLayout, first: wgpu::RenderPipeline, down: wgpu::RenderPipeline, up: wgpu::RenderPipeline, rays: wgpu::RenderPipeline, last: wgpu::RenderPipeline, smooth: wgpu::Sampler, pics: Option<Pics> }
struct Pics { size: [u32; 2], /** what the city is drawn to */ full: wgpu::TextureView, glow: Vec<wgpu::TextureView>, rays: wgpu::TextureView }
/// Where the sun stands in the picture (0 to 1, from the top left), how strong its rays and the glow are; its colour, night; time, rain.
pub struct Look { pub sun: [f32; 2], pub rays: f32, pub glow: f32, pub col: [f32; 3], pub night: f32, pub time: f32, pub rain: f32 }

impl Post {
    pub fn new(d: &wgpu::Device, format: wgpu::TextureFormat) -> Post {
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("post"), source: wgpu::ShaderSource::Wgsl(concat!(include_str!("tone.wgsl"), include_str!("post.wgsl")).into()) });
        let tex = |b| wgpu::BindGroupLayoutEntry { binding: b, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None };
        let lay = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("post"), entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None }, tex(1), tex(2), tex(3), wgpu::BindGroupLayoutEntry { binding: 4, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None }] });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&lay], push_constant_ranges: &[] }); let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let pipe = |f: &str, format, add: bool| d.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some(f), layout: Some(&pl), vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() }, fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(f), targets: &[Some(wgpu::ColorTargetState { format, blend: add.then_some(wgpu::BlendState { color: one, alpha: one }), write_mask: wgpu::ColorWrites::ALL })], compilation_options: Default::default() }), primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview: None, cache: None });
        Post { first: pipe("first", FORMAT, false), down: pipe("down", FORMAT, false), up: pipe("up", FORMAT, true), rays: pipe("rays", FORMAT, false), last: pipe("last", format, false), lay, smooth: d.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }), pics: None }
    }
    /// Lets go of the pictures while the level does not need them.
    pub fn rest(&mut self) { self.pics = None; }
    /// The picture that the city is to be drawn to.
    pub fn target(&mut self, d: &wgpu::Device, size: [u32; 2]) -> &wgpu::TextureView {
        if self.pics.as_ref().is_none_or(|p| p.size != size) { let t = |part: u32| d.create_texture(&wgpu::TextureDescriptor { label: Some("post"), size: wgpu::Extent3d { width: (size[0] / part).max(1), height: (size[1] / part).max(1), depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }).create_view(&Default::default()); self.pics = Some(Pics { size, full: t(1), glow: (1..=STEPS).map(|k| t(1 << k)).collect(), rays: t(4) }); }
        &self.pics.as_ref().unwrap().full
    }
    pub fn run(&self, d: &wgpu::Device, enc: &mut wgpu::CommandEncoder, to: &wgpu::TextureView, l: &Look) {
        let Some(p) = &self.pics else { return }; let [w, h] = p.size.map(|v| v as f32); let data: [f32; 12] = [l.sun[0], l.sun[1], l.rays, l.glow, l.col[0], l.col[1], l.col[2], l.night, w, h, l.time.fract(), l.rain];
        let u = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("post"), contents: bytemuck::cast_slice(&data), usage: wgpu::BufferUsages::UNIFORM });
        let mut go = |pipe: &wgpu::RenderPipeline, from: [&wgpu::TextureView; 3], to: &wgpu::TextureView, keep: bool| {
            let v = wgpu::BindingResource::TextureView; let bind = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.lay, entries: &[wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: v(from[0]) }, wgpu::BindGroupEntry { binding: 2, resource: v(from[1]) }, wgpu::BindGroupEntry { binding: 3, resource: v(from[2]) }, wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&self.smooth) }] });
            let mut r = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("post"), color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, resolve_target: None, ops: wgpu::Operations { load: if keep { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) }, store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None }); r.set_pipeline(pipe); r.set_bind_group(0, &bind, &[]); r.draw(0..3, 0..1);
        };
        let one = |v| [v, v, v]; go(&self.first, one(&p.full), &p.glow[0], false); for k in 1..STEPS { go(&self.down, one(&p.glow[k - 1]), &p.glow[k], false); } for k in (1..STEPS).rev() { go(&self.up, one(&p.glow[k]), &p.glow[k - 1], true); }
        go(&self.rays, one(&p.full), &p.rays, false); go(&self.last, [&p.full, &p.glow[0], &p.rays], to, false);
    }
}
