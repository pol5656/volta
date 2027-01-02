// DLSS through NVIDIA's Streamline, FSR through AMD's FidelityFX and XeSS with Intel's own calls, as their public headers
// describe them. All three are given the same (vendor::Info and Hand) on a list of commands of our own, between two of
// wgpu's: wgpu must find every picture in the state in which it left it. Pictures are made up by a chain of pictures that
// belongs to the maker, so then it is theirs that is shown, and not wgpu's.
use super::*;
use std::ffi::{c_char, c_void, CStr, CString};
use std::mem::{transmute_copy, ManuallyDrop};
use std::ptr::{null, null_mut};
use windows::core::{Interface, GUID, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HMODULE, HWND};
use windows::Win32::Graphics::{Direct3D12::*, Dxgi::Common::*, Dxgi::*};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

type P = *mut c_void;
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES(0x40 | 0x80); // by pixels and by everything else
const DRAWN: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_RENDER_TARGET;

// ---------- libraries
struct Lib { m: HMODULE, version: [u16; 3] }
impl Lib {
    /// Libraries stay until the game ends: their threads may outlive what was made with them.
    fn open(name: &str) -> Result<Lib, String> { let p = folder().join(name); let w = wide(&p.to_string_lossy()); let m = unsafe { LoadLibraryExW(PCWSTR(w.as_ptr()), None, LOAD_WITH_ALTERED_SEARCH_PATH) }.map_err(|e| format!("{name}: {}", e.message()))?; Ok(Lib { m, version: version(&w) }) }
    fn has(&self, name: &str) -> bool { let n = CString::new(name).unwrap(); unsafe { GetProcAddress(self.m, windows::core::PCSTR(n.as_ptr() as *const u8)) }.is_some() }
    /// F must be what the headers say the name is.
    unsafe fn get<F: Copy>(&self, name: &str) -> Result<F, String> { let n = CString::new(name).unwrap(); let f = GetProcAddress(self.m, windows::core::PCSTR(n.as_ptr() as *const u8)).ok_or_else(|| format!("{name} is missing in the library"))?; debug_assert_eq!(size_of::<F>(), size_of_val(&f)); Ok(transmute_copy(&f)) }
}
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn version(w: &[u16]) -> [u16; 3] { unsafe { let n = GetFileVersionInfoSizeW(PCWSTR(w.as_ptr()), None); if n == 0 { return [0; 3]; } let mut b = vec![0u8; n as usize]; if GetFileVersionInfoW(PCWSTR(w.as_ptr()), 0, n, b.as_mut_ptr() as P).is_err() { return [0; 3]; } let (mut p, mut l) = (null_mut::<c_void>(), 0u32); let root = wide("\\"); if !VerQueryValueW(b.as_ptr() as *const c_void, PCWSTR(root.as_ptr()), &mut p, &mut l).as_bool() || (l as usize) < size_of::<VS_FIXEDFILEINFO>() { return [0; 3]; } let f = (p as *const VS_FIXEDFILEINFO).read_unaligned(); [(f.dwFileVersionMS >> 16) as u16, f.dwFileVersionMS as u16, (f.dwFileVersionLS >> 16) as u16] } }

// ---------- a list of commands between two of wgpu's
struct Lists { d: ID3D12Device, queue: ID3D12CommandQueue, alloc: Vec<ID3D12CommandAllocator>, list: ID3D12GraphicsCommandList, fence: ID3D12Fence, event: HANDLE, n: u64 }
impl Lists {
    fn new(d: &ID3D12Device, queue: &ID3D12CommandQueue) -> windows::core::Result<Lists> { unsafe { let mut alloc = Vec::new(); for _ in 0..4 { alloc.push(d.CreateCommandAllocator::<ID3D12CommandAllocator>(D3D12_COMMAND_LIST_TYPE_DIRECT)?); } let list: ID3D12GraphicsCommandList = d.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc[0], None)?; list.Close()?; Ok(Lists { d: d.clone(), queue: queue.clone(), alloc, list, fence: d.CreateFence(0, D3D12_FENCE_FLAG_NONE)?, event: CreateEventW(None, false, false, None)?, n: 0 }) } }
    /// However long it takes, unless the card is lost: what it still reads must not be written over.
    fn wait(&self, n: u64) -> windows::core::Result<()> { unsafe { if self.fence.GetCompletedValue() < n { self.fence.SetEventOnCompletion(n, self.event)?; while WaitForSingleObject(self.event, 1000).0 != 0 { self.d.GetDeviceRemovedReason()?; } } } Ok(()) }
    fn open(&mut self) -> windows::core::Result<ID3D12GraphicsCommandList> { self.n += 1; self.wait(self.n.saturating_sub(self.alloc.len() as u64))?; let a = &self.alloc[self.n as usize % self.alloc.len()]; unsafe { a.Reset()?; self.list.Reset(a, None)?; } Ok(self.list.clone()) }
    fn close(&mut self) -> windows::core::Result<()> { unsafe { self.list.Close()?; self.queue.ExecuteCommandLists(&[Some(self.list.cast()?)]); self.queue.Signal(&self.fence, self.n) } }
    /// Until the card has done all it was asked.
    fn idle(&mut self) { self.n += 1; if unsafe { self.queue.Signal(&self.fence, self.n) }.is_ok() { let _ = self.wait(self.n); } }
}
impl Drop for Lists { fn drop(&mut self) { self.idle(); let _ = unsafe { CloseHandle(self.event) }; } }
fn turn(l: &ID3D12GraphicsCommandList, all: &[(&ID3D12Resource, D3D12_RESOURCE_STATES, D3D12_RESOURCE_STATES)]) {
    // the barrier only borrows the picture: nothing is counted up or down
    let b: Vec<D3D12_RESOURCE_BARRIER> = all.iter().filter(|q| q.1 != q.2).map(|(r, a, b)| D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE, Anonymous: D3D12_RESOURCE_BARRIER_0 { Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER { pResource: unsafe { transmute_copy(*r) }, Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, StateBefore: *a, StateAfter: *b }) } }).collect(); if !b.is_empty() { unsafe { l.ResourceBarrier(&b); } }
}
fn raw(t: &wgpu::Texture) -> Result<ID3D12Resource, String> { unsafe { t.as_hal::<wgpu::hal::api::Dx12, _, _>(|t| t.map(|t| t.raw_resource().clone())) }.ok_or_else(|| "not a picture of Direct3D 12".into()) }
fn dx<T>(r: windows::core::Result<T>, what: &str) -> Result<T, String> { r.map_err(|e| format!("{what}: {}", e.message())) }

// ---------- AMD FidelityFX (ffx_api.h, ffx_upscale.h, ffx_framegeneration.h)
#[repr(C)] struct Ffx { create: unsafe extern "C" fn(*mut P, P, *const c_void) -> u32, destroy: unsafe extern "C" fn(*mut P, *const c_void) -> u32, configure: unsafe extern "C" fn(*mut P, *const c_void) -> u32, query: unsafe extern "C" fn(*mut P, P) -> u32, dispatch: unsafe extern "C" fn(*mut P, *const c_void) -> u32 }
impl Clone for Ffx { fn clone(&self) -> Ffx { *self } } impl Copy for Ffx {}
#[repr(C)] #[derive(Clone, Copy)] struct Head { kind: u64, next: P }
fn head(kind: u64, next: P) -> Head { Head { kind, next } }
#[repr(C)] #[derive(Clone, Copy)] struct FfxPic { r: P, kind: u32, format: u32, w: u32, h: u32, depth: u32, mips: u32, flags: u32, usage: u32, state: u32 }
const NOTHING: FfxPic = FfxPic { r: null_mut(), kind: 0, format: 0, w: 0, h: 0, depth: 0, mips: 0, flags: 0, usage: 0, state: 0 };
fn pic(r: &ID3D12Resource, state: u32) -> FfxPic { let d = unsafe { r.GetDesc() }; FfxPic { r: r.as_raw(), kind: 2, format: match d.Format { DXGI_FORMAT_R16G16B16A16_FLOAT => 4, DXGI_FORMAT_R8G8B8A8_UNORM => 10, DXGI_FORMAT_B8G8R8A8_UNORM => 14, DXGI_FORMAT_R16G16_FLOAT => 18, DXGI_FORMAT_R32_FLOAT => 28, _ => 0 }, w: d.Width as u32, h: d.Height, depth: 1, mips: 1, flags: 0, usage: if d.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) { 2 } else { 0 }, state } }
#[repr(C)] struct FfxBack { h: Head, device: P }
#[repr(C)] struct FfxUp { h: Head, flags: u32, inner: [u32; 2], outer: [u32; 2], say: Option<unsafe extern "C" fn(u32, *const u16)> }
#[repr(C)] struct FfxGrow { h: Head, list: P, colour: FfxPic, depth: FfxPic, moved: FfxPic, exposure: FfxPic, reactive: FfxPic, mixed: FfxPic, out: FfxPic, jit: [f32; 2], scale: [f32; 2], inner: [u32; 2], outer: [u32; 2], sharpen: bool, sharp: f32, ms: f32, pre: f32, reset: bool, near: f32, far: f32, fov: f32, metres: f32, flags: u32 }
#[repr(C)] struct FfxChain { h: Head, chain: *mut P, hwnd: HWND, desc: *const DXGI_SWAP_CHAIN_DESC1, full: P, factory: P, queue: P }
#[repr(C)] struct FfxGen { h: Head, flags: u32, outer: [u32; 2], inner: [u32; 2], format: u32 }
#[repr(C)] struct FfxHow { h: Head, chain: P, present: P, present_of: P, make: Option<unsafe extern "C" fn(P, P) -> u32>, make_of: P, on: bool, aside: bool, plain: FfxPic, flags: u32, only: bool, rect: [i32; 4], id: u64 }
#[repr(C)] struct FfxReady { h: Head, id: u64, flags: u32, list: P, inner: [u32; 2], jit: [f32; 2], scale: [f32; 2], ms: f32, reset: bool, near: f32, far: f32, fov: f32, metres: f32, depth: FfxPic, moved: FfxPic }
#[repr(C)] struct FfxEye { h: Head, at: [f32; 3], up: [f32; 3], right: [f32; 3], ahead: [f32; 3] }
#[repr(C)] struct FfxName { h: Head, id: u64, name: *const c_char }
/// Which headers this was written after: the newer libraries want to know.
#[repr(C)] struct FfxOf { h: Head, version: u32 }
/// What the made-up picture is asked with, from a thread of AMD's.
struct FfxMake { api: Ffx, ctx: P }
unsafe extern "C" fn ffx_make(what: P, of: P) -> u32 { let m = &mut *(of as *mut FfxMake); (m.api.dispatch)(&mut m.ctx, what) }
unsafe extern "C" fn ffx_say(kind: u32, text: *const u16) { if kind == 0 { eprintln!("FSR: {}", PCWSTR(text).to_string().unwrap_or_default()); } }
fn ffx(r: u32, what: &str) -> Result<(), String> { if r == 0 { Ok(()) } else { Err(format!("{what} ({r})")) } }
impl Ffx {
    /// Says which headers this was written after, or, if an older library does not know what that is, nothing.
    unsafe fn make(&self, ctx: &mut P, first: &mut Head, kind: u64, version: u32) -> u32 { let next = first.next; let mut of = FfxOf { h: head(kind, next), version }; first.next = &mut of as *mut _ as P; let mut r = (self.create)(ctx, first as *mut Head as P, null()); first.next = next; if r != 0 { *ctx = null_mut(); r = (self.create)(ctx, first as *mut Head as P, null()); } r }
    fn open() -> Result<Ffx, String> { let l = Lib::open(if there(FILES[FSR].0[0]) { FILES[FSR].0[0] } else { FSR_OLD })?; unsafe { Ok(Ffx { create: l.get("ffxCreateContext")?, destroy: l.get("ffxDestroyContext")?, configure: l.get("ffxConfigure")?, query: l.get("ffxQuery")?, dispatch: l.get("ffxDispatch")? }) } }
    /// The name of what really answers: FSR 4 where the card can do it, FSR 3 elsewhere.
    fn name(&self, ctx: &mut P) -> String { let mut q = FfxName { h: head(6, null_mut()), id: 0, name: null() }; if unsafe { (self.query)(ctx, &mut q as *mut _ as P) } == 0 && !q.name.is_null() { format!("FSR {}", unsafe { CStr::from_ptr(q.name) }.to_string_lossy()) } else { "FSR".into() } }
}

// ---------- Intel XeSS (xess_d3d12.h, xefg_swapchain_d3d12.h, xell_d3d12.h)
#[derive(Clone, Copy)] struct Xe { create: unsafe extern "C" fn(P, *mut P) -> i32, init: unsafe extern "C" fn(P, *const XeInit) -> i32, scale: unsafe extern "C" fn(P, f32, f32) -> i32, run: unsafe extern "C" fn(P, P, *const XeRun) -> i32, destroy: unsafe extern "C" fn(P) -> i32 }
#[repr(C)] struct XeInit { out: [u32; 2], quality: u32, flags: u32, nodes: [u32; 2], buffers: P, a: u64, textures: P, b: u64, library: P }
#[repr(C)] struct XeRun { colour: P, moved: P, depth: P, exposure: P, mask: P, out: P, jit: [f32; 2], expose: f32, reset: u32, inner: [u32; 2], at: [[u32; 2]; 6], heap: P, offset: u32 }
#[derive(Clone, Copy)] struct Ll { create: unsafe extern "C" fn(P, *mut P) -> i32, mode: unsafe extern "C" fn(P, *const [u32; 2]) -> i32, sleep: unsafe extern "C" fn(P, u32) -> i32, mark: unsafe extern "C" fn(P, u32, u32) -> i32, destroy: unsafe extern "C" fn(P) -> i32 }
#[derive(Clone, Copy)] struct Xg { create: unsafe extern "C" fn(P, *mut P) -> i32, calm: unsafe extern "C" fn(P, P) -> i32, init: unsafe extern "C" fn(P, HWND, *const DXGI_SWAP_CHAIN_DESC1, P, P, P, *const XgInit) -> i32, chain: unsafe extern "C" fn(P, *const GUID, *mut P) -> i32, pic: unsafe extern "C" fn(P, P, u32, *const XgPic) -> i32, frame: unsafe extern "C" fn(P, u32, *const XgFrame) -> i32, id: unsafe extern "C" fn(P, u32) -> i32, on: unsafe extern "C" fn(P, u32) -> i32, many: unsafe extern "C" fn(P, u32) -> i32, what: unsafe extern "C" fn(P, *mut XgWhat) -> i32, destroy: unsafe extern "C" fn(P) -> i32 }
#[repr(C)] struct XgInit { app: P, flags: u32, most: u32, nodes: [u32; 2], buffers: P, a: u64, textures: P, b: u64, library: P, ui: u32 }
#[repr(C)] struct XgPic { kind: u32, valid: u32, at: [u32; 2], size: [u32; 2], r: P, state: u32 }
#[repr(C)] struct XgFrame { view: [f32; 16], proj: [f32; 16], jit: [f32; 2], scale: [f32; 2], reset: u32, ms: f32 }
#[repr(C)] #[derive(Default)] struct XgWhat { heaps: u32, a: u64, b: u64, c: u64, most: u32 }
fn xe(r: i32, what: &str) -> Result<(), String> { if r >= 0 { Ok(()) } else { Err(format!("{what} ({r})")) } }

// ---------- NVIDIA Streamline (sl_core_types.h, sl_dlss.h, sl_dlss_g.h, sl_reflex.h, sl_pcl.h)
#[repr(C)] #[derive(Clone, Copy)] struct Base { next: *const c_void, kind: GUID, version: usize }
fn base(a: u32, b: u16, c: u16, d: [u8; 8], version: usize) -> Base { Base { next: null(), kind: GUID { data1: a, data2: b, data3: c, data4: d }, version } }
#[repr(C)] struct SlPrefs { b: Base, console: bool, log: u32, paths: *const *const u16, n_paths: u32, logs: *const u16, alloc: P, free: P, say: Option<unsafe extern "C" fn(u32, *const c_char)>, flags: u64, load: *const u32, n_load: u32, app: u32, engine: u32, engine_version: *const c_char, project: *const c_char, api: u32 }
#[repr(C)] struct SlCard { b: Base, luid: *const c_void, n: u32, vk: P }
#[repr(C)] struct SlView { b: Base, k: u32 }
#[repr(C)] struct SlPic { b: Base, kind: u8, r: P, mem: P, view: P, state: u32, w: u32, h: u32, format: u32, mips: u32, layers: u32, gpu: u64, flags: u32, usage: u32, inside: u16, rest: u16 }
#[repr(C)] struct SlTag { b: Base, r: *const SlPic, kind: u32, life: u32, top: u32, left: u32, w: u32, h: u32 }
#[repr(C)] struct SlConst { b: Base, proj: [f32; 16], unproj: [f32; 16], lens: [f32; 16], back: [f32; 16], forth: [f32; 16], jit: [f32; 2], scale: [f32; 2], pin: [f32; 2], at: [f32; 3], up: [f32; 3], right: [f32; 3], ahead: [f32; 3], near: f32, far: f32, fov: f32, aspect: f32, invalid: f32, inverted: u8, camera: u8, three: u8, reset: u8, ortho: u8, dilated: u8, jittered: u8, apart: f32 }
#[repr(C)] struct SlDlss { b: Base, mode: u32, w: u32, h: u32, sharp: f32, pre: f32, expose: f32, hdr: u8, ix: u8, iy: u8, presets: [u32; 6], auto: u8, alpha: u8 }
#[repr(C)] struct SlGen { b: Base, mode: u32, many: u32, flags: u32, sizes: [u32; 12], error: P, r15: u8, queues: u32, ui: u8, rate: f32 }
#[repr(C)] struct SlGenIs { b: Base, memory: u64, status: u32, least: u32, shown: u32, most: u32, r4: u8, vsync: u8, fence: P, value: u64, dynamic: u8 }
#[repr(C)] struct SlReflex { b: Base, mode: u32, limit: u32, marks: bool, key: u16, thread: u32 }
type SlF<A> = unsafe extern "C" fn(A) -> i32; type SlF2<A, B> = unsafe extern "C" fn(A, B) -> i32;
struct Sl { more: bool, version: [u16; 3], by_frame: bool, token: SlF2<*mut P, *const u32>, constants: unsafe extern "C" fn(*const SlConst, P, *const SlView) -> i32, tag: P, run: unsafe extern "C" fn(u32, P, *const *const c_void, u32, P) -> i32, free: SlF2<u32, *const SlView>, upgrade: SlF<*mut P>, dlss: SlF2<*const SlView, *const SlDlss>, gen: Option<SlF2<*const SlView, *const SlGen>>, gen_is: Option<unsafe extern "C" fn(*const SlView, *mut SlGenIs, *const SlGen) -> i32>, sleep: Option<SlF<P>>, mark: Option<SlF2<u32, P>> }
unsafe impl Send for Sl {} unsafe impl Sync for Sl {}
static SL: std::sync::OnceLock<Result<Sl, String>> = std::sync::OnceLock::new();
unsafe extern "C" fn sl_say(kind: u32, text: *const c_char) { if kind == 2 { eprintln!("Streamline: {}", CStr::from_ptr(text).to_string_lossy().trim_end()); } }
fn sl(r: i32, what: &str) -> Result<(), String> { if r == 0 { Ok(()) } else { Err(match r { 2 => "the driver is too old".into(), 3 => "Windows is too old".into(), 4 => "hardware-accelerated GPU scheduling is off in the settings of Windows".into(), 6 | 7 => "this graphics card cannot do it".into(), _ => format!("{what} ({r})") }) } }
const DLSS_G: u32 = 1000;
impl Sl {
    /// Streamline can be begun once in the life of a program.
    fn open(d: &ID3D12Device) -> Result<Sl, String> { unsafe {
        let l = Lib::open("sl.interposer.dll")?; let more = has_more(DLSS); let dir = wide(&folder().to_string_lossy()); let paths = [dir.as_ptr()]; let load = [0u32, DLSS_G, 3, 4]; let by_frame = l.has("slSetTagForFrame"); let (engine, project) = (CString::new("1.0").unwrap(), CString::new("5b0a2f6e-6d1c-4a5e-9a53-70c1d6b8f2a4").unwrap());
        let prefs = SlPrefs { b: base(0x1ca10965, 0xbf8e, 0x432b, [0x8d, 0xa1, 0x67, 0x16, 0xd8, 0x79, 0xfb, 0x14], 1), console: false, log: 1, paths: paths.as_ptr(), n_paths: 1, logs: null(), alloc: null_mut(), free: null_mut(), say: Some(sl_say), flags: 1 | 1 << 2 | 1 << 5 | if by_frame { 1 << 7 } else { 0 }, load: load.as_ptr(), n_load: if more { 4 } else { 1 }, app: 0, engine: 0, engine_version: engine.as_ptr(), project: project.as_ptr(), api: 1 };
        let v = l.version; let sdk = (v[0] as u64) << 48 | (v[1] as u64) << 32 | (v[2] as u64) << 16 | 0xfedc; let init: SlF2<*const SlPrefs, u64> = l.get("slInit")?; sl(init(&prefs, sdk), "Streamline did not begin")?;
        let set: SlF<P> = l.get("slSetD3DDevice")?; sl(set(d.as_raw()), "Streamline did not take the graphics card")?; let luid = d.GetAdapterLuid(); let card = SlCard { b: base(0x0677315f, 0xa746, 0x4492, [0x9f, 0x42, 0xcb, 0x61, 0x42, 0xc9, 0xc3, 0xd4], 1), luid: &luid as *const _ as *const c_void, n: 8, vk: null_mut() };
        let can: SlF2<u32, *const SlCard> = l.get("slIsFeatureSupported")?; sl(can(0, &card), "DLSS is not there")?; let more = more && match sl(can(DLSS_G, &card), "no made-up pictures") { Ok(()) => true, Err(e) => { eprintln!("DLSS, made-up pictures: {e}"); false } };
        let find: unsafe extern "C" fn(u32, *const c_char, *mut P) -> i32 = l.get("slGetFeatureFunction")?; let f = |k: u32, n: &str| { let mut p = null_mut(); let c = CString::new(n).unwrap(); sl(find(k, c.as_ptr(), &mut p), n).ok().filter(|_| !p.is_null()).map(|_| p) };
        let dlss = f(0, "slDLSSSetOptions").ok_or("slDLSSSetOptions is missing")?; if let Some(on) = f(3, "slReflexSetOptions").filter(|_| more) { let on: SlF<*const SlReflex> = transmute_copy(&on); on(&SlReflex { b: base(0xf03af81a, 0x6d0b, 0x4902, [0xa6, 0x51, 0xc4, 0x96, 0x5e, 0x21, 0x54, 0x34], 1), mode: 1, limit: 0, marks: false, key: 0, thread: 0 }); }
        Ok(Sl { more, version: version(&wide(&folder().join("nvngx_dlss.dll").to_string_lossy())), by_frame, token: l.get("slGetNewFrameToken")?, constants: l.get("slSetConstants")?, tag: l.get(if by_frame { "slSetTagForFrame" } else { "slSetTag" })?, run: l.get("slEvaluateFeature")?, free: l.get("slFreeResources")?, upgrade: l.get("slUpgradeInterface")?, dlss: transmute_copy(&dlss), gen: f(DLSS_G, "slDLSSGSetOptions").filter(|_| more).map(|p| transmute_copy(&p)), gen_is: f(DLSS_G, "slDLSSGGetState").filter(|_| more).map(|p| transmute_copy(&p)), sleep: f(3, "slReflexSleep").filter(|_| more).map(|p| transmute_copy(&p)), mark: f(4, "slPCLSetMarker").filter(|_| more).map(|p| transmute_copy(&p)) })
    } }
    fn tags(&self, token: P, list: &ID3D12GraphicsCommandList, all: &[(&ID3D12Resource, u32, D3D12_RESOURCE_STATES)]) -> Result<(), String> {
        let view = sl_view(); let pics: Vec<SlPic> = all.iter().map(|(r, _, s)| { let d = unsafe { r.GetDesc() }; SlPic { b: base(0x3a9d70cf, 0x2418, 0x4b72, [0x83, 0x91, 0x13, 0xf8, 0x72, 0x1c, 0x72, 0x61], 1), kind: 0, r: r.as_raw(), mem: null_mut(), view: null_mut(), state: s.0 as u32, w: d.Width as u32, h: d.Height, format: d.Format.0 as u32, mips: 1, layers: 1, gpu: 0, flags: 0, usage: 0, inside: 0, rest: 0 } }).collect();
        let tags: Vec<SlTag> = all.iter().zip(&pics).map(|(q, p)| SlTag { b: base(0x4c6a5aad, 0xb445, 0x496c, [0x87, 0xff, 0x1a, 0xf3, 0x84, 0x5b, 0xe6, 0x53], 1), r: p, kind: q.1, life: 0, top: 0, left: 0, w: p.w, h: p.h }).collect();
        unsafe { sl(if self.by_frame { let f: unsafe extern "C" fn(P, *const SlView, *const SlTag, u32, P) -> i32 = transmute_copy(&self.tag); f(token, &view, tags.as_ptr(), tags.len() as u32, list.as_raw()) } else { let f: unsafe extern "C" fn(*const SlView, *const SlTag, u32, P) -> i32 = transmute_copy(&self.tag); f(&view, tags.as_ptr(), tags.len() as u32, list.as_raw()) }, "the pictures were not taken") }
    }
    fn make(&self, many: usize) -> i32 { let Some(f) = self.gen else { return 0 }; let o = sl_gen(many); unsafe { f(&sl_view(), &o) } }
}
fn sl_view() -> SlView { SlView { b: base(0x171b6435, 0x9b3c, 0x4fc8, [0x99, 0x94, 0xfb, 0xe5, 0x25, 0x69, 0xaa, 0xa4], 1), k: 0 } }
fn sl_gen(many: usize) -> SlGen { SlGen { b: base(0xfac5f1cb, 0x2dfd, 0x4f36, [0xa1, 0xe6, 0x3a, 0x9e, 0x86, 0x52, 0x56, 0xc5], 5), mode: (many > 0) as u32, many: many.max(1) as u32, flags: 0, sizes: [0; 12], error: null_mut(), r15: 2, queues: 0, ui: 0, rate: 0.0 } }

// ---------- the three of them as one
enum With { Dlss(&'static Sl), Fsr { api: Ffx, up: P }, Xess { api: Xe, ctx: P } }
enum Own { Dlss { queue: ID3D12CommandQueue, fence: ID3D12Fence, n: u64 }, Fsr { chain: P, make: Box<FfxMake> }, Xess { g: Xg, h: P } }
struct Show { chain: Option<IDXGISwapChain3>, lists: Option<Lists>, own: Own, size: [u32; 2], between: usize, tear: bool }
pub struct Vendor { maker: usize, d: ID3D12Device, lists: Option<Lists>, queue: ID3D12CommandQueue, with: With, sizes: [[u32; 2]; 2], id: u32, begun: bool, token: P, info: Option<Info>, show: Option<Show>, /** Intel's, against waiting: what it makes up needs it */ ll: Option<(Ll, P)>, most: usize }
// Only the thread that draws touches it.
unsafe impl Send for Vendor {}
impl Vendor {
    pub fn open(maker: usize, d: &wgpu::Device, q: &wgpu::Queue) -> Result<Vendor, String> {
        let _ = q; let (d, queue) = unsafe { d.as_hal::<wgpu::hal::api::Dx12, _, _>(|d| d.map(|d| (d.raw_device().clone(), d.raw_queue().clone()))) }.ok_or("the game was opened without Direct3D 12")?; let lists = dx(Lists::new(&d, &queue), "a list of commands")?; let mut most = 0; let mut ll = None;
        let with = match maker {
            DLSS => { let s = SL.get_or_init(|| Sl::open(&d)).as_ref().map_err(|e| e.clone())?; if let Some(f) = s.gen_is { let mut i = SlGenIs { b: base(0xcc8ac8e1, 0xa179, 0x44f5, [0x97, 0xfa, 0xe7, 0x41, 0x12, 0xf9, 0xbc, 0x61], 4), memory: 0, status: 0, least: 0, shown: 0, most: 0, r4: 0, vsync: 0, fence: null_mut(), value: 0, dynamic: 0 }; most = if unsafe { f(&sl_view(), &mut i, null()) } == 0 && i.most > 0 { i.most as usize } else { 1 }; } With::Dlss(s) }
            FSR => { most = has_more(FSR) as usize; With::Fsr { api: Ffx::open()?, up: null_mut() } }
            XESS => unsafe { let l = Lib::open("libxess.dll")?; let api = Xe { create: l.get("xessD3D12CreateContext")?, init: l.get("xessD3D12Init")?, scale: l.get("xessSetVelocityScale")?, run: l.get("xessD3D12Execute")?, destroy: l.get("xessDestroyContext")? }; let mut ctx = null_mut(); xe((api.create)(d.as_raw(), &mut ctx), "XeSS did not begin")?;
                if has_more(XESS) { let got = Lib::open("libxell.dll").and_then(|l| Ok(Ll { create: l.get("xellD3D12CreateContext")?, mode: l.get("xellSetSleepMode")?, sleep: l.get("xellSleep")?, mark: l.get("xellAddMarkerData")?, destroy: l.get("xellDestroyContext")? })).and_then(|f| { let mut c = null_mut(); xe((f.create)(d.as_raw(), &mut c), "XeLL did not begin")?; Ok((f, c)) }); match got { Ok(q) => { ll = Some(q); most = 3; } Err(e) => eprintln!("XeSS, made-up pictures: {e}") } }
                With::Xess { api, ctx } },
            _ => return Err("nobody's".into()),
        };
        let mut v = Vendor { maker, d, lists: Some(lists), queue, with, sizes: [[0; 2]; 2], id: 0, begun: false, token: null_mut(), info: None, show: None, ll, most }; v.tell(); Ok(v)
    }
    fn tell(&mut self) { let n = match &mut self.with { With::Dlss(s) => format!("DLSS {}.{}.{}", s.version[0], s.version[1], s.version[2]), With::Fsr { api, up } if !up.is_null() => api.name(up), With::Fsr { .. } => "FSR".into(), With::Xess { .. } => { let v = version(&wide(&folder().join("libxess.dll").to_string_lossy())); format!("XeSS {}.{}.{}", v[0], v[1], v[2]) } }; says(self.maker, Ok((n, self.most))); }
    pub fn maker(&self) -> usize { self.maker }
    /// A new picture begins. Whoever shows pictures of its own says when it is best to begin, so that the mouse is not late.
    pub fn begin(&mut self) { if self.begun { return; } self.begun = true; self.id += 1; if let With::Dlss(s) = self.with { unsafe { let mut t = null_mut(); if (s.token)(&mut t, &self.id) == 0 { self.token = t; } if let Some(f) = s.sleep.filter(|_| self.show.as_ref().is_some_and(|s| s.between > 0) && !self.token.is_null()) { f(self.token); } } } else if let Some((f, c)) = &self.ll { if self.show.is_some() { unsafe { (f.sleep)(*c, self.id); } } } self.mark(0); }
    /// How far the picture has come: 0 and 1 the town is moved, 2 and 3 it is drawn, 4 and 5 it is shown.
    pub fn mark(&mut self, k: u32) { if self.show.is_none() || !self.begun { return; } unsafe { if let With::Dlss(s) = self.with { if let Some(f) = s.mark.filter(|_| !self.token.is_null()) { f(k, self.token); } } else if let Some((f, c)) = &self.ll { (f.mark)(*c, self.id, k); } } }
    fn fit(&mut self, i: &Info) -> Result<(), String> {
        if self.sizes == [i.inner, i.outer] { return Ok(()); } self.lists.as_mut().unwrap().idle(); self.sizes = [i.inner, i.outer]; let less = i.outer[0] as f32 / i.inner[0].max(1) as f32; let near = |l: &[(f32, u32)]| l.iter().min_by(|a, b| (a.0 - less).abs().total_cmp(&(b.0 - less).abs())).unwrap().1;
        match &mut self.with {
            With::Dlss(s) => sl(unsafe { (s.dlss)(&sl_view(), &SlDlss { b: base(0x6ac826e4, 0x4c61, 0x4101, [0xa9, 0x2d, 0x63, 0x8d, 0x42, 0x10, 0x57, 0xb8], 3), mode: near(&[(1.0, 6), (1.5, 3), (1.7, 2), (2.0, 1), (3.0, 4)]), w: i.outer[0], h: i.outer[1], sharp: 0.0, pre: 1.0, expose: 1.0, hdr: 0, ix: 0, iy: 0, presets: [0; 6], auto: 0, alpha: 0 }) }, "DLSS did not take the size")?,
            With::Fsr { api, up } => unsafe { if !up.is_null() { (api.destroy)(up, null()); *up = null_mut(); } let back = FfxBack { h: head(2, null_mut()), device: self.d.as_raw() }; let mut c = FfxUp { h: head(0x10000, &back as *const _ as P), flags: 1 << 3 | 1 << 4 | 1 << 8, inner: i.inner, outer: i.outer, say: Some(ffx_say) }; ffx(api.make(up, &mut *(&mut c as *mut FfxUp as *mut Head), 0x1000b, 4 << 22 | 1 << 12 | 2), "FSR did not begin")?; self.tell(); },
            With::Xess { api, ctx } => unsafe { xe((api.init)(*ctx, &XeInit { out: i.outer, quality: near(&[(1.0, 106), (1.3, 105), (1.5, 104), (1.7, 103), (2.0, 102), (2.3, 101), (3.0, 100)]), flags: 1 << 1 | 1 << 6, nodes: [0; 2], buffers: null_mut(), a: 0, textures: null_mut(), b: 0, library: null_mut() }), "XeSS did not take the size")?; xe((api.scale)(*ctx, i.inner[0] as f32, i.inner[1] as f32), "XeSS did not take the motion")?; },
        }
        Ok(())
    }
    /// Enlarges one picture. What was given is in the state wgpu left it in before and after.
    pub fn grow(&mut self, hand: &mut Hand, i: &Info) -> Result<(), String> {
        self.begin(); self.fit(i)?; self.info = Some(*i); let given = [raw(&hand.given[0])?, raw(&hand.given[1])?, raw(&hand.given[2])?]; let got = raw(&hand.got)?; let was = if std::mem::take(&mut hand.first) { DRAWN } else { READ }; const WRITE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let l = dx(self.lists.as_mut().unwrap().open(), "a list of commands")?; turn(&l, &[(&given[0], DRAWN, READ), (&given[1], DRAWN, READ), (&given[2], DRAWN, READ), (&got, was, WRITE)]); let size = i.inner.map(|v| v as f32); let more = self.show.as_ref().is_some_and(|s| s.between > 0); let ms = (i.dt * 1000.0).clamp(0.5, 100.0); let (right, up, ahead) = (i.rot.x_axis.to_array(), i.rot.y_axis.to_array(), (-i.rot.z_axis).to_array());
        let done = match &mut self.with {
            With::Dlss(s) => { let cols = |m: Mat4| m.to_cols_array(); let c = SlConst { b: base(0xdcd35ad7, 0x4e4a, 0x4bad, [0xa9, 0x0c, 0xe0, 0xc4, 0x9e, 0xb2, 0x3a, 0xfe], 2), proj: cols(i.proj), unproj: cols(i.proj.inverse()), lens: cols(Mat4::IDENTITY), back: cols(i.back), forth: cols(i.back.inverse()), jit: i.jit, scale: [1.0; 2], pin: [0.0; 2], at: i.eye.to_array(), up, right, ahead, near: crate::scale::NEAR, far: 100_000.0, fov: i.fov, aspect: i.outer[0] as f32 / i.outer[1].max(1) as f32, invalid: f32::MAX, inverted: 1, camera: 1, three: 0, reset: i.fresh as u8, ortho: 0, dilated: 0, jittered: 0, apart: 40.0 };
                let view = sl_view(); let inputs = [&view as *const _ as *const c_void]; sl(unsafe { (s.constants)(&c, self.token, &view) }, "the camera was not taken").and_then(|_| s.tags(self.token, &l, &[(&given[0], 3, READ), (&got, 4, WRITE), (&given[1], 0, READ), (&given[2], 1, READ)])).and_then(|_| sl(unsafe { (s.run)(0, self.token, inputs.as_ptr(), 1, l.as_raw()) }, "DLSS did not enlarge")) }
            With::Fsr { api, up: ctx } => { let r = 4 | 8; let d = FfxGrow { h: head(0x10001, null_mut()), list: l.as_raw(), colour: pic(&given[0], r), depth: pic(&given[1], r), moved: pic(&given[2], r), exposure: NOTHING, reactive: NOTHING, mixed: NOTHING, out: pic(&got, 2), jit: i.jit, scale: size, inner: i.inner, outer: i.outer, sharpen: false, sharp: 0.0, ms, pre: 1.0, reset: i.fresh, near: f32::MAX, far: crate::scale::NEAR, fov: i.fov, metres: 1.0, flags: 1 << 1 };
                let mut done = ffx(unsafe { (api.dispatch)(ctx, &d as *const _ as *const c_void) }, "FSR did not enlarge"); if let (Some(Show { own: Own::Fsr { make, .. }, .. }), true, true) = (&mut self.show, more, done.is_ok()) { let eye = FfxEye { h: head(0x2000a, null_mut()), at: i.eye.to_array(), up, right, ahead }; let p = FfxReady { h: head(0x20004, &eye as *const _ as P), id: self.id as u64, flags: 0, list: l.as_raw(), inner: i.inner, jit: i.jit, scale: size, ms, reset: i.fresh, near: f32::MAX, far: crate::scale::NEAR, fov: i.fov, metres: 1.0, depth: pic(&given[1], r), moved: pic(&given[2], r) }; done = ffx(unsafe { (api.dispatch)(&mut make.ctx, &p as *const _ as *const c_void) }, "FSR did not make ready for more pictures"); } done }
            With::Xess { api, ctx } => { let r = XeRun { colour: given[0].as_raw(), moved: given[2].as_raw(), depth: given[1].as_raw(), exposure: null_mut(), mask: null_mut(), out: got.as_raw(), jit: i.jit, expose: 1.0, reset: i.fresh as u32, inner: i.inner, at: [[0; 2]; 6], heap: null_mut(), offset: 0 };
                let mut done = xe(unsafe { (api.run)(*ctx, l.as_raw(), &r) }, "XeSS did not enlarge"); if let (Some(Show { own: Own::Xess { g, h }, .. }), true, true) = (&self.show, more, done.is_ok()) { for (k, q) in [(1, &given[1]), (2, &given[2])] { done = done.and(xe(unsafe { (g.pic)(*h, l.as_raw(), self.id, &XgPic { kind: k, valid: 1, at: [0; 2], size: i.inner, r: q.as_raw(), state: READ.0 as u32 }) }, "XeSS did not take the depth and the motion")); } let view = Mat4::from_mat3(i.rot.transpose()) * Mat4::from_translation(-i.eye); done = done.and(xe(unsafe { (g.frame)(*h, self.id, &XgFrame { view: view.to_cols_array(), proj: i.proj.to_cols_array(), jit: i.jit, scale: size, reset: i.fresh as u32, ms }) }, "XeSS did not take the camera")); } done }
        };
        turn(&l, &[(&given[0], READ, DRAWN), (&given[1], READ, DRAWN), (&given[2], READ, DRAWN), (&got, WRITE, was)]); dx(self.lists.as_mut().unwrap().close(), "a list of commands")?; done
    }
    /// Whether it must show the pictures itself: to make some up, and DLSS always.
    pub fn wants(&self, between: usize) -> bool { self.maker == DLSS || between.min(self.most) > 0 }
    /// The size of the pictures it shows, and how many it makes up for each.
    pub fn shows(&self) -> Option<([u32; 2], usize)> { self.show.as_ref().map(|s| (s.size, s.between)) }
    /// Takes over the window. wgpu must have let go of it.
    pub fn show(&mut self, window: isize, size: [u32; 2], format: wgpu::TextureFormat, between: usize) -> Result<(), String> {
        self.hide(); let between = between.min(self.most); let hwnd = HWND(window as P); let f = match format { wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Bgra8Unorm => DXGI_FORMAT_B8G8R8A8_UNORM, _ => DXGI_FORMAT_R8G8B8A8_UNORM };
        unsafe {
            let factory: IDXGIFactory5 = dx(CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)), "the way to the screen")?; let mut can = 0i32; let tear = factory.CheckFeatureSupport(DXGI_FEATURE_PRESENT_ALLOW_TEARING, &mut can as *mut _ as P, 4).is_ok() && can != 0;
            let desc = DXGI_SWAP_CHAIN_DESC1 { Width: size[0], Height: size[1], Format: f, Stereo: false.into(), SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 3, Scaling: DXGI_SCALING_STRETCH, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD, AlphaMode: DXGI_ALPHA_MODE_UNSPECIFIED, Flags: if tear { DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING.0 as u32 } else { 0 } }; let mut p = null_mut();
            let (own, lists) = match &mut self.with {
                With::Dlss(s) => { // what makes the pictures up must know the queue they are shown with
                    let mut q = self.d.clone().into_raw(); let r = (s.upgrade)(&mut q); let d = ID3D12Device::from_raw(q); sl(r, "Streamline did not take the graphics card")?; let queue: ID3D12CommandQueue = dx(d.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() }), "a queue")?; let mut q = factory.clone().into_raw(); let r = (s.upgrade)(&mut q); let fac = IDXGIFactory5::from_raw(q); sl(r, "Streamline did not take the screen")?;
                    let c = dx(fac.CreateSwapChainForHwnd(&queue, hwnd, &desc, None, None), "the pictures for the screen")?; p = dx(c.cast::<IDXGISwapChain3>(), "the pictures for the screen")?.into_raw(); let r = s.make(between); if r != 0 { eprintln!("DLSS, made-up pictures: {r}"); } let lists = dx(Lists::new(&self.d, &queue), "a list of commands")?; (Own::Dlss { queue, fence: dx(self.d.CreateFence(0, D3D12_FENCE_FLAG_NONE), "a fence")?, n: 0 }, lists) }
                With::Fsr { api, .. } => { let mut chain = null_mut(); let mut c = FfxChain { h: head(0x30006, null_mut()), chain: &mut p, hwnd, desc: &desc, full: null_mut(), factory: factory.as_raw(), queue: self.queue.as_raw() }; ffx(api.make(&mut chain, &mut *(&mut c as *mut FfxChain as *mut Head), 0x3000b, 4 << 22), "FSR did not take the screen")?;
                    let back = FfxBack { h: head(2, null_mut()), device: self.d.as_raw() }; let mut g = FfxGen { h: head(0x20001, &back as *const _ as P), flags: 1 << 3 | 1 << 4, outer: size, inner: size, format: if f == DXGI_FORMAT_B8G8R8A8_UNORM { 14 } else { 10 } }; let mut make = Box::new(FfxMake { api: *api, ctx: null_mut() }); let r = api.make(&mut make.ctx, &mut *(&mut g as *mut FfxGen as *mut Head), 0x2000e, 4 << 22 | 2); if r != 0 { drop(IDXGISwapChain3::from_raw(p)); (api.destroy)(&mut chain, null()); return ffx(r, "FSR cannot make up pictures"); } (Own::Fsr { chain, make }, dx(Lists::new(&self.d, &self.queue), "a list of commands")?) }
                With::Xess { .. } => { let (lf, lc) = self.ll.as_ref().ok_or("libxell.dll is missing")?; let l = Lib::open("libxess_fg.dll")?; let g = Xg { create: l.get("xefgSwapChainD3D12CreateContext")?, calm: l.get("xefgSwapChainSetLatencyReduction")?, init: l.get("xefgSwapChainD3D12InitFromSwapChainDesc")?, chain: l.get("xefgSwapChainD3D12GetSwapChainPtr")?, pic: l.get("xefgSwapChainD3D12TagFrameResource")?, frame: l.get("xefgSwapChainTagFrameConstants")?, id: l.get("xefgSwapChainSetPresentId")?, on: l.get("xefgSwapChainSetEnabled")?, many: l.get("xefgSwapChainSetNumInterpolatedFrames").unwrap_or(xg_one), what: l.get("xefgSwapChainGetProperties")?, destroy: l.get("xefgSwapChainDestroy")? }; (lf.mode)(*lc, &[0, 1]);
                    let mut h = null_mut(); xe((g.create)(self.d.as_raw(), &mut h), "XeSS cannot make up pictures")?; let r = xe((g.calm)(h, *lc), "XeSS did not take XeLL").and_then(|_| { let mut w = XgWhat::default(); if (g.what)(h, &mut w) >= 0 && w.most > 0 { self.most = w.most as usize; } let n = between.min(self.most) as u32; xe((g.init)(h, hwnd, &desc, null_mut(), self.queue.as_raw(), factory.as_raw(), &XgInit { app: null_mut(), flags: 1, most: n, nodes: [0; 2], buffers: null_mut(), a: 0, textures: null_mut(), b: 0, library: null_mut(), ui: 0 }), "XeSS did not take the screen") }).and_then(|_| xe((g.chain)(h, &IDXGISwapChain3::IID, &mut p), "XeSS gave no pictures for the screen")); if let Err(e) = r { (g.destroy)(h); return Err(e); } (g.many)(h, between.min(self.most) as u32); let r = xe((g.on)(h, 1), "XeSS did not begin to make up pictures"); if r.is_err() { eprintln!("{}", r.unwrap_err()); } (Own::Xess { g, h }, dx(Lists::new(&self.d, &self.queue), "a list of commands")?) }
            };
            if p.is_null() { return Err("no pictures for the screen".into()); } let _ = factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER); self.show = Some(Show { chain: Some(IDXGISwapChain3::from_raw(p)), lists: Some(lists), own, size, between: between.min(self.most), tear }); self.tell(); Ok(())
        }
    }
    /// Gives the window back.
    pub fn hide(&mut self) {
        let Some(mut s) = self.show.take() else { return }; self.lists.as_mut().unwrap().idle(); if let Some(l) = &mut s.lists { l.idle(); }
        unsafe { match (&mut s.own, &self.with) {
            (Own::Fsr { chain, make }, _) => { let c = s.chain.take(); let how = FfxHow { h: head(0x20002, null_mut()), chain: c.as_ref().map_or(null_mut(), |c| c.as_raw()), present: null_mut(), present_of: null_mut(), make: None, make_of: null_mut(), on: false, aside: false, plain: NOTHING, flags: 0, only: false, rect: [0; 4], id: self.id as u64 }; (make.api.configure)(&mut make.ctx, &how as *const _ as *const c_void); let w = head(0x30007, null_mut()); (make.api.dispatch)(chain, &w as *const _ as *const c_void); (make.api.destroy)(&mut make.ctx, null()); drop(c); (make.api.destroy)(chain, null()); }
            (Own::Xess { g, h }, _) => { (g.on)(*h, 0); s.chain = None; (g.destroy)(*h); }
            (Own::Dlss { .. }, With::Dlss(f)) => { f.make(0); (f.free)(DLSS_G, &sl_view()); s.chain = None; } _ => {}
        } }
    }
    /// Shows what was drawn, and what comes between. plain: the same picture before anything was written over it. Gives back how many pictures were shown for this one.
    pub fn present(&mut self, canvas: &wgpu::Texture, plain: &wgpu::Texture, vsync: bool) -> Result<f32, String> {
        self.mark(3); let (canvas, plain) = (raw(canvas)?, raw(plain)?); let id = self.id; let (src, dst, put) = (D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PRESENT); let Some(s) = &mut self.show else { return Err("nothing to show with".into()) }; let chain = s.chain.clone().unwrap(); let lists = s.lists.as_mut().unwrap(); let more = s.between > 0 && self.info.is_some();
        unsafe {
            if let Own::Dlss { queue, fence, n } = &mut s.own { *n += 1; dx(self.queue.Signal(&*fence, *n), "a fence")?; dx(queue.Wait(&*fence, *n), "a fence")?; } let back: ID3D12Resource = dx(chain.GetBuffer(chain.GetCurrentBackBufferIndex()), "the next picture")?; let l = dx(lists.open(), "a list of commands")?;
            if more { match (&s.own, &self.with) { (Own::Dlss { .. }, With::Dlss(f)) => { turn(&l, &[(&plain, dst, READ)]); f.tags(self.token, &l, &[(&plain, 2, READ)])?; turn(&l, &[(&plain, READ, dst)]); } (Own::Xess { g, h }, _) => { xe((g.pic)(*h, l.as_raw(), id, &XgPic { kind: 0, valid: 1, at: [0; 2], size: s.size, r: plain.as_raw(), state: dst.0 as u32 }), "XeSS did not take the picture")?; } _ => {} } }
            turn(&l, &[(&canvas, DRAWN, src), (&back, put, dst)]); l.CopyResource(&back, &canvas); turn(&l, &[(&canvas, src, DRAWN), (&back, dst, put)]); dx(lists.close(), "a list of commands")?;
            match &mut s.own { Own::Fsr { make, .. } => { let of = &mut **make as *mut FfxMake; let how = FfxHow { h: head(0x20002, null_mut()), chain: chain.as_raw(), present: null_mut(), present_of: null_mut(), make: Some(ffx_make), make_of: of as P, on: more, aside: false, plain: pic(&plain, 1 << 5), flags: 0, only: false, rect: [0, 0, s.size[0] as i32, s.size[1] as i32], id: id as u64 }; ffx((make.api.configure)(&mut (*of).ctx, &how as *const _ as *const c_void), "FSR did not take the picture")?; } Own::Xess { g, h } => { xe((g.id)(*h, id), "XeSS did not take the number")?; } Own::Dlss { .. } => {} }
            let dlss = matches!(s.own, Own::Dlss { .. }); let (between, tear) = (s.between, s.tear); drop(back); self.mark(4); let r = if vsync && !dlss { chain.Present(1, DXGI_PRESENT(0)) } else { chain.Present(0, if tear { DXGI_PRESENT_ALLOW_TEARING } else { DXGI_PRESENT(0) }) }; self.mark(5); self.begun = false; self.info = None; dx(r.ok(), "the picture was not shown")?;
            // the next picture waits until what was given for this one has been read
            if let Some(Show { own: Own::Dlss { queue, fence, n }, .. }) = &mut self.show { *n += 1; dx(queue.Signal(&*fence, *n), "a fence")?; dx(self.queue.Wait(&*fence, *n), "a fence")?; } Ok(1.0 + if more { between as f32 } else { 0.0 })
        }
    }
}
unsafe extern "C" fn xg_one(_: P, _: u32) -> i32 { 0 }
impl Drop for Vendor { fn drop(&mut self) { self.hide(); self.lists = None; unsafe { match &mut self.with { With::Fsr { api, up } => if !up.is_null() { (api.destroy)(up, null()); }, With::Xess { api, ctx } => { (api.destroy)(*ctx); } With::Dlss(s) => { (s.free)(0, &sl_view()); } } if let Some((f, c)) = self.ll.take() { (f.destroy)(c); } } } }

// What the C++ headers of the makers come to on a 64-bit Windows: with a field too many the game is not built.
macro_rules! long { ($($t:ty: $n:literal)*) => { const _: () = { $(assert!(size_of::<$t>() == $n);)* }; } }
macro_rules! stands { ($($t:ident.$f:ident: $n:literal)*) => { const _: () = { $(assert!(std::mem::offset_of!($t, $f) == $n);)* }; } }
long! { SlPrefs: 144 SlCard: 56 SlView: 40 SlPic: 112 SlTag: 64 SlConst: 456 SlDlss: 88 SlGen: 120 SlGenIs: 88 SlReflex: 48 FfxPic: 48 FfxBack: 24 FfxUp: 48 FfxGrow: 432 FfxChain: 64 FfxGen: 40 FfxHow: 144 FfxReady: 184 FfxEye: 64 FfxName: 32 FfxOf: 24 XeInit: 64 XeRun: 136 XgInit: 72 XgPic: 40 XgFrame: 152 XgWhat: 40 }
stands! { SlPrefs.flags: 88 SlPrefs.project: 128 SlPrefs.api: 136 SlPic.state: 64 SlPic.gpu: 88 SlTag.life: 44 SlTag.top: 48 SlConst.jit: 352 SlConst.near: 424 SlConst.inverted: 444 SlConst.reset: 447 SlConst.apart: 452 SlDlss.w: 36 SlDlss.hdr: 56 SlDlss.presets: 60 SlDlss.auto: 84 SlGen.many: 36 SlGen.error: 96 SlGenIs.most: 52 SlReflex.thread: 44 FfxGrow.jit: 360 FfxGrow.flags: 428 FfxHow.plain: 64 FfxHow.id: 136 FfxReady.depth: 88 XeRun.inner: 64 XeRun.heap: 120 XgPic.r: 24 XgWhat.most: 32 }
