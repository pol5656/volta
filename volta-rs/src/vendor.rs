// The enlargers of the makers of graphics cards, and the pictures they make up between two drawn ones: DLSS, FSR and XeSS.
// None of their files is part of the game. Whoever owns a game that has them copies them into the folder `upscalers`; here
// they are found, asked what they can do, and handed what scale.rs knows. They exist for Direct3D 12 on Windows alone
// (vendor_win.rs); everywhere else, and for whoever has no such files, the game enlarges by itself.
use crate::lang::tr;
use crate::t;
use glam::{Mat3, Mat4, Vec3};
use std::sync::Mutex;
#[cfg(windows)] #[path = "vendor_win.rs"] mod win;
#[cfg(windows)] pub use win::Vendor;

pub const NAMES: [&str; 4] = ["Volta", "NVIDIA DLSS", "AMD FSR", "Intel XeSS"];
#[cfg_attr(not(windows), allow(dead_code))] pub const DLSS: usize = 1; pub const FSR: usize = 2; #[cfg_attr(not(windows), allow(dead_code))] pub const XESS: usize = 3;
/// What each needs, and what it needs besides to make up pictures. AMD's came as one file first and as several later.
const FILES: [(&[&str], &[&str]); 4] = [(&[], &[]), (&["sl.interposer.dll", "sl.common.dll", "sl.dlss.dll", "nvngx_dlss.dll"], &["sl.dlss_g.dll", "nvngx_dlssg.dll", "sl.reflex.dll", "sl.pcl.dll"]), (&["amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_upscaler_dx12.dll"], &["amd_fidelityfx_framegeneration_dx12.dll"]), (&["libxess.dll"], &["libxess_fg.dll", "libxell.dll"])];
#[cfg_attr(not(windows), allow(dead_code))] pub const FSR_OLD: &str = "amd_fidelityfx_dx12.dll";

/// What a maker is told about a picture. Motion is where each dot was in the last picture less where it is now, in parts of the picture.
#[derive(Clone, Copy, Debug)] #[cfg_attr(not(windows), allow(dead_code))] pub struct Info { /** the shift, in dots drawn */ pub jit: [f32; 2], pub inner: [u32; 2], pub outer: [u32; 2], pub fresh: bool, /** seconds since the last */ pub dt: f32, pub fov: f32, pub eye: Vec3, pub rot: Mat3, /** how it is projected, without the shift */ pub proj: Mat4, /** from this picture to the last */ pub back: Mat4 }
/// What is handed over: the colours, the depth and the motion; and where the enlarged picture is put.
#[cfg_attr(not(windows), allow(dead_code))] pub struct Hand { pub given: [wgpu::Texture; 3], pub got: wgpu::Texture, pub first: bool }

static SAYS: Mutex<[Option<Result<(String, usize), String>>; 4]> = Mutex::new([None, None, None, None]);
#[cfg_attr(not(windows), allow(dead_code))] pub fn says(maker: usize, what: Result<(String, usize), String>) { if let Err(e) = &what { eprintln!("{}: {e}", NAMES[maker]); } SAYS.lock().unwrap()[maker] = Some(what); }
pub fn folder() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("upscalers") }
fn there(f: &str) -> bool { folder().join(f).is_file() }
pub fn has(maker: usize) -> bool { maker > 0 && (FILES[maker].0.iter().all(|f| there(f)) || maker == FSR && there(FSR_OLD)) }
/// Whether the files that make up pictures are there too.
pub fn has_more(maker: usize) -> bool { has(maker) && (FILES[maker].1.iter().all(|f| there(f)) || maker == FSR && there(FSR_OLD)) }
/// How many pictures can be made up for each one drawn.
pub fn between(maker: usize) -> usize { if !cfg!(windows) || !has_more(maker) { return 0; } match &SAYS.lock().unwrap()[maker] { Some(Ok(q)) => q.1, Some(Err(_)) => 0, None => [0, 5, 1, 3][maker] } }
/// What the options say about one of them.
pub fn about(maker: usize) -> String {
    if maker == 0 { return t!("Made by the game itself, out of the pictures before. It works on every graphics card."); } if !cfg!(windows) { return t!("{} only exists on Windows. The game's own works here.", NAMES[maker]); }
    if !has(maker) { return t!("Copy these files of a game of yours into volta-rs/upscalers: {}", FILES[maker].0.iter().chain(FILES[maker].1).copied().collect::<Vec<_>>().join(", ")); }
    match &SAYS.lock().unwrap()[maker] { None => tr("It begins the next time the game is opened.").into(), Some(Ok((v, _))) => t!("At work: {}", v), Some(Err(e)) => t!("It could not begin, so the game's own is at work: {}", e) }
}
/// Which way to the graphics card to ask for: theirs need Direct3D 12.
pub fn backends(maker: usize) -> wgpu::Backends { if cfg!(windows) && has(maker) { wgpu::Backends::DX12 } else { wgpu::Backends::PRIMARY } }
/// The newer translator of shaders, if it lies in the folder too: with it Direct3D 12 can cast rays.
pub fn options() -> wgpu::BackendOptions { let (a, b) = (folder().join("dxcompiler.dll"), folder().join("dxil.dll")); wgpu::BackendOptions { dx12: wgpu::Dx12BackendOptions { shader_compiler: if a.is_file() && b.is_file() { wgpu::Dx12Compiler::DynamicDxc { dxc_path: a.to_string_lossy().into(), dxil_path: b.to_string_lossy().into() } } else { wgpu::Dx12Compiler::Fxc } }, ..Default::default() } }

/// Where there is no Windows there is none of this.
#[cfg(not(windows))] pub enum Vendor {}
#[cfg(not(windows))] impl Vendor {
    pub fn open(maker: usize, _: &wgpu::Device, _: &wgpu::Queue) -> Result<Vendor, String> { Err(NAMES[maker].into()) }
    pub fn maker(&self) -> usize { match *self {} } pub fn begin(&mut self) { match *self {} } pub fn mark(&mut self, _: u32) { match *self {} }
    pub fn grow(&mut self, _: &mut Hand, _: &Info) -> Result<(), String> { match *self {} } pub fn wants(&self, _: usize) -> bool { match *self {} } pub fn shows(&self) -> Option<([u32; 2], usize)> { match *self {} }
    pub fn show(&mut self, _: isize, _: [u32; 2], _: wgpu::TextureFormat, _: usize) -> Result<(), String> { match *self {} } pub fn hide(&mut self) { match *self {} } pub fn present(&mut self, _: &wgpu::Texture, _: &wgpu::Texture, _: bool) -> Result<f32, String> { match *self {} }
}
