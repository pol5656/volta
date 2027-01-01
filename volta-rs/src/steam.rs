// Steam Audio (Valve, Apache 2.0): how a head hears where a sound comes from, what stands in between, and how the houses answer. Only what the game uses of its C interface is written out here.
// The library is not part of the game: `node bake/bake.mjs steam` puts it in assets/steam, and it is loaded while the game runs. Without it `Steam::load` says why, and the mixing desk (sound.rs) goes by left and right as it always did.
use glam::{Quat, Vec3};
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::Arc;

/// Dots worked out at a time: 5.3 thousandths of a second.
pub const N: usize = 256;
/// Channels of the sound that is all round, and of the echo in it (Ambisonics, second and first order).
pub const ROUND: usize = 9; pub const BACK: usize = 4;
/// How long the houses go on answering, in seconds.
const TAIL: f32 = 1.3;
const RATE: i32 = crate::sound::RATE as i32;
type H = *mut c_void;

#[repr(C)] #[derive(Clone, Copy, Default, Debug)] pub struct P3 { x: f32, y: f32, z: f32 }
impl From<Vec3> for P3 { fn from(v: Vec3) -> P3 { P3 { x: v.x, y: v.y, z: v.z } } }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Axes { right: P3, up: P3, ahead: P3, origin: P3 }
impl Axes { fn of(at: Vec3, q: Quat) -> Axes { Axes { right: (q * Vec3::X).into(), up: (q * Vec3::Y).into(), ahead: (q * Vec3::NEG_Z).into(), origin: at.into() } } }
#[repr(C)] struct ContextSettings { version: u32, log: H, alloc: H, free: H, simd: i32, flags: i32 }
#[repr(C)] struct AudioSettings { rate: i32, frame: i32 }
#[repr(C)] struct HrtfSettings { kind: i32, file: H, data: H, size: i32, volume: f32, norm: i32 }
#[repr(C)] struct Buffer { channels: i32, samples: i32, data: *mut *mut f32 }
#[repr(C)] struct BinauralParams { dir: P3, between: i32, blend: f32, hrtf: H, delays: H }
#[repr(C)] struct EncodeParams { dir: P3, order: i32 }
#[repr(C)] struct Layout { kind: i32, n: i32, speakers: H }
#[repr(C)] struct DecodeSettings { layout: Layout, hrtf: H, order: i32 }
#[repr(C)] struct DecodeParams { order: i32, hrtf: H, axes: Axes, binaural: i32 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct DirectParams { flags: i32, kind: i32, far: f32, air: [f32; 3], face: f32, seen: f32, through: [f32; 3] }
#[repr(C)] struct ReflectSettings { kind: i32, size: i32, channels: i32 }
/// What the houses answer just now. The long part stays with the library, which changes it under way.
#[repr(C)] #[derive(Clone, Copy)] pub struct Answer { kind: i32, ir: H, times: [f32; 3], eq: [f32; 3], delay: i32, channels: i32, size: i32, tan: H, slot: i32 }
unsafe impl Send for Answer {}
#[repr(C)] struct Material { absorbs: [f32; 3], scatters: f32, lets: [f32; 3] }
#[repr(C)] struct SceneSettings { kind: i32, calls: [H; 4], data: H, embree: H, radeon: H }
#[repr(C)] struct MeshSettings { nv: i32, nt: i32, nm: i32, v: *const P3, t: *const [i32; 3], which: *const i32, m: *const Material }
#[repr(C)] struct SimSettings { flags: i32, scene: i32, reflect: i32, seen: i32, rays: i32, spread: i32, long: f32, order: i32, sources: i32, threads: i32, batch: i32, vis: i32, rate: i32, frame: i32, devices: [H; 3] }
#[repr(C)] #[derive(Clone, Copy)] struct Model<const K: usize> { kind: i32, k: [f32; K], call: H, data: H, dirty: i32 }
#[repr(C)] #[derive(Clone, Copy)] struct Face { weight: f32, power: f32, call: H, data: H }
#[repr(C)] #[derive(Clone, Copy)] struct Inputs { flags: i32, direct: i32, source: Axes, far: Model<1>, air: Model<3>, face: Face, how: i32, radius: f32, samples: i32, reverb: [f32; 3], hybrid: [f32; 2], baked: i32, which: [i32; 6], probes: H, vis: [f32; 3], order: i32, check: i32, other: i32, through: i32, bend: H }
#[repr(C)] struct Shared { ear: Axes, rays: i32, bounces: i32, long: f32, order: i32, near: f32, call: H, data: H }
#[repr(C)] struct Outputs { direct: DirectParams, back: Answer, paths: [u64; 12] }
// The sizes the C compiler gives them in the header of version 4.8.1: a library that reads past the end of one would bring the game down.
#[cfg(target_pointer_width = "64")] const _: () = { use std::mem::size_of as s; assert!(s::<ContextSettings>() == 40 && s::<HrtfSettings>() == 40 && s::<BinauralParams>() == 40 && s::<DecodeSettings>() == 32 && s::<DecodeParams>() == 72 && s::<DirectParams>() == 44 && s::<Answer>() == 72 && s::<SceneSettings>() == 64 && s::<MeshSettings>() == 48 && s::<SimSettings>() == 80 && s::<Inputs>() == 264 && std::mem::offset_of!(Inputs, how) == 152 && std::mem::offset_of!(Inputs, through) == 248 && std::mem::offset_of!(Outputs, back) == 48 && s::<Shared>() == 88 && s::<Outputs>() == 216); };

macro_rules! api { ($($f:ident: $n:literal ( $($t:ty),* ) $(-> $r:ty)?;)*) => {
    struct Api { $($f: unsafe extern "system" fn($($t),*) $(-> $r)?,)* _lib: libloading::Library }
    impl Api { unsafe fn open(path: &std::path::Path) -> Result<Api, libloading::Error> { let lib = libloading::Library::new(path)?; $(let $f = *lib.get(concat!($n, "\0").as_bytes())?;)* Ok(Api { $($f,)* _lib: lib }) } }
} }
api! {
    context: "iplContextCreate"(*const ContextSettings, *mut H) -> i32; context_end: "iplContextRelease"(*mut H);
    hrtf: "iplHRTFCreate"(H, *const AudioSettings, *const HrtfSettings, *mut H) -> i32; hrtf_end: "iplHRTFRelease"(*mut H);
    ears: "iplBinauralEffectCreate"(H, *const AudioSettings, *const H, *mut H) -> i32; ears_end: "iplBinauralEffectRelease"(*mut H); ears_reset: "iplBinauralEffectReset"(H); ears_do: "iplBinauralEffectApply"(H, *const BinauralParams, *const Buffer, *mut Buffer) -> i32;
    way: "iplDirectEffectCreate"(H, *const AudioSettings, *const i32, *mut H) -> i32; way_end: "iplDirectEffectRelease"(*mut H); way_reset: "iplDirectEffectReset"(H); way_do: "iplDirectEffectApply"(H, *const DirectParams, *const Buffer, *mut Buffer) -> i32;
    round: "iplAmbisonicsEncodeEffectCreate"(H, *const AudioSettings, *const i32, *mut H) -> i32; round_end: "iplAmbisonicsEncodeEffectRelease"(*mut H); round_reset: "iplAmbisonicsEncodeEffectReset"(H); round_do: "iplAmbisonicsEncodeEffectApply"(H, *const EncodeParams, *const Buffer, *mut Buffer) -> i32;
    decode: "iplAmbisonicsDecodeEffectCreate"(H, *const AudioSettings, *const DecodeSettings, *mut H) -> i32; decode_end: "iplAmbisonicsDecodeEffectRelease"(*mut H); decode_do: "iplAmbisonicsDecodeEffectApply"(H, *const DecodeParams, *const Buffer, *mut Buffer) -> i32;
    back: "iplReflectionEffectCreate"(H, *const AudioSettings, *const ReflectSettings, *mut H) -> i32; back_end: "iplReflectionEffectRelease"(*mut H); back_do: "iplReflectionEffectApply"(H, *const Answer, *const Buffer, *mut Buffer, H) -> i32;
    embree: "iplEmbreeDeviceCreate"(H, H, *mut H) -> i32; embree_end: "iplEmbreeDeviceRelease"(*mut H);
    scene: "iplSceneCreate"(H, *const SceneSettings, *mut H) -> i32; scene_end: "iplSceneRelease"(*mut H); scene_done: "iplSceneCommit"(H);
    mesh: "iplStaticMeshCreate"(H, *const MeshSettings, *mut H) -> i32; mesh_end: "iplStaticMeshRelease"(*mut H); mesh_add: "iplStaticMeshAdd"(H, H);
    sim: "iplSimulatorCreate"(H, *const SimSettings, *mut H) -> i32; sim_end: "iplSimulatorRelease"(*mut H); sim_scene: "iplSimulatorSetScene"(H, H); sim_shared: "iplSimulatorSetSharedInputs"(H, i32, *const Shared); sim_done: "iplSimulatorCommit"(H); sim_direct: "iplSimulatorRunDirect"(H); sim_back: "iplSimulatorRunReflections"(H);
    source: "iplSourceCreate"(H, *const i32, *mut H) -> i32; source_end: "iplSourceRelease"(*mut H); source_add: "iplSourceAdd"(H, H); source_in: "iplSourceSetInputs"(H, i32, *const Inputs); source_out: "iplSourceGetOutputs"(H, i32, *mut Outputs);
}

/// The library, its context and the measured head (the one that comes with it).
pub struct Steam { api: Api, ctx: H, hrtf: H }
// The context and the head may be used from any thread: that is how the library is meant.
unsafe impl Send for Steam {} unsafe impl Sync for Steam {}
const SET: AudioSettings = AudioSettings { rate: RATE, frame: N as i32 };
fn made(code: i32, h: H, what: &str) -> Result<H, String> { if code == 0 && !h.is_null() { Ok(h) } else { Err(format!("Steam Audio: no {what} ({code})")) } }

impl Steam {
    pub const FILE: &'static str = if cfg!(windows) { "phonon.dll" } else if cfg!(target_os = "macos") { "libphonon.dylib" } else { "libphonon.so" };
    pub fn load(assets: &str) -> Result<Arc<Steam>, String> {
        let p = std::path::Path::new(assets).join("steam").join(Steam::FILE); if !p.is_file() { return Err(format!("{} is missing. Run: node volta-rs/bake/bake.mjs steam", p.display())); } let p = std::path::absolute(&p).map_err(|e| e.to_string())?;
        unsafe { let api = Api::open(&p).map_err(|e| e.to_string())?; let mut ctx = null_mut(); let c = (api.context)(&ContextSettings { version: 4 << 16 | 8 << 8 | 1, log: null_mut(), alloc: null_mut(), free: null_mut(), simd: 3, flags: 0 }, &mut ctx); let ctx = made(c, ctx, "context")?;
            let mut hrtf = null_mut(); let c = (api.hrtf)(ctx, &SET, &HrtfSettings { kind: 0, file: null_mut(), data: null_mut(), size: 0, volume: 1.0, norm: 1 }, &mut hrtf); let s = Steam { api, ctx, hrtf }; made(c, hrtf, "head")?; Ok(Arc::new(s)) }
    }
}
impl Drop for Steam { fn drop(&mut self) { unsafe { if !self.hrtf.is_null() { (self.api.hrtf_end)(&mut self.hrtf); } (self.api.context_end)(&mut self.ctx); } } }

fn one(x: &[f32; N]) -> [*mut f32; 1] { [x.as_ptr() as *mut f32] }
fn buf(p: &mut [*mut f32]) -> Buffer { Buffer { channels: p.len() as i32, samples: N as i32, data: p.as_mut_ptr() } }

/// What one sound goes through on its way: the air and the walls, and then the head, or else its place in the sound that is all round.
pub struct Way { s: Arc<Steam>, way: H, ears: H, round: H }
unsafe impl Send for Way {}
impl Way {
    pub fn new(s: &Arc<Steam>) -> Result<Way, String> { let a = &s.api; let (mut w, mut e, mut r) = (null_mut(), null_mut(), null_mut()); unsafe { let c = [(a.way)(s.ctx, &SET, &1, &mut w), (a.ears)(s.ctx, &SET, &s.hrtf, &mut e), (a.round)(s.ctx, &SET, &2, &mut r)]; let q = Way { s: s.clone(), way: w, ears: e, round: r }; if c == [0; 3] { Ok(q) } else { Err("Steam Audio: no effects".into()) } } }
    /// Ready for another sound.
    pub fn reset(&mut self) { unsafe { (self.s.api.way_reset)(self.way); (self.s.api.ears_reset)(self.ears); (self.s.api.round_reset)(self.round); } }
    /// far: metres of air. seen: how much of it is in sight, 0 to 1. through: what walls let through of the low, the middle and the high.
    pub fn travel(&mut self, far: f32, seen: f32, through: [f32; 3], x: &[f32; N], out: &mut [f32; N]) { let p = DirectParams { flags: 2 | 8 | 16, kind: 1, far: 1.0, air: [0.0002, 0.0017, 0.0182].map(|k: f32| (-k * far).exp()), face: 1.0, seen, through }; let (mut i, mut o) = (one(x), [out.as_mut_ptr()]); unsafe { (self.s.api.way_do)(self.way, &p, &buf(&mut i), &mut buf(&mut o)); } }
    /// Into the two ears. dir: as seen from the head, x right, y up, z behind. blend: 1 wholly there, 0 in the middle of the head.
    pub fn hear(&mut self, dir: Vec3, blend: f32, x: &[f32; N], out: &mut [[f32; N]; 2]) { let p = BinauralParams { dir: dir.into(), between: 1, blend, hrtf: self.s.hrtf, delays: null_mut() }; let [l, r] = out; let (mut i, mut o) = (one(x), [l.as_mut_ptr(), r.as_mut_ptr()]); unsafe { (self.s.api.ears_do)(self.ears, &p, &buf(&mut i), &mut buf(&mut o)); } }
    /// Added to the sound that is all round. dir: in the directions of the town.
    pub fn place(&mut self, dir: Vec3, x: &[f32; N], out: &mut [[f32; N]; ROUND]) { let p = EncodeParams { dir: dir.into(), order: 2 }; let mut own = [[0.0; N]; ROUND]; let mut i = one(x); let mut o = own.each_mut().map(|c| c.as_mut_ptr()); unsafe { (self.s.api.round_do)(self.round, &p, &buf(&mut i), &mut buf(&mut o)); } for (a, b) in out.iter_mut().zip(&own) { for (a, b) in a.iter_mut().zip(b) { *a += b; } } }
}
impl Drop for Way { fn drop(&mut self) { let a = &self.s.api; unsafe { if !self.way.is_null() { (a.way_end)(&mut self.way); } if !self.ears.is_null() { (a.ears_end)(&mut self.ears); } if !self.round.is_null() { (a.round_end)(&mut self.round); } } } }

/// Hears all that is round the head at once, however many sounds went into it, and lets the houses answer.
pub struct Dome { s: Arc<Steam>, decode: H, back: H }
unsafe impl Send for Dome {}
impl Dome {
    pub fn new(s: &Arc<Steam>) -> Result<Dome, String> { let a = &s.api; let (mut d, mut b) = (null_mut(), null_mut()); unsafe { let c = [(a.decode)(s.ctx, &SET, &DecodeSettings { layout: Layout { kind: 1, n: 2, speakers: null_mut() }, hrtf: s.hrtf, order: 2 }, &mut d), (a.back)(s.ctx, &SET, &ReflectSettings { kind: 0, size: (TAIL * RATE as f32) as i32, channels: BACK as i32 }, &mut b)]; let q = Dome { s: s.clone(), decode: d, back: b }; if c == [0; 2] { Ok(q) } else { Err("Steam Audio: no echo".into()) } } }
    pub fn hear(&mut self, head: Quat, phones: bool, x: &mut [[f32; N]; ROUND], out: &mut [[f32; N]; 2]) { let p = DecodeParams { order: 2, hrtf: self.s.hrtf, axes: Axes::of(Vec3::ZERO, head), binaural: phones as i32 }; let mut i = x.each_mut().map(|c| c.as_mut_ptr()); let [l, r] = out; let mut o = [l.as_mut_ptr(), r.as_mut_ptr()]; unsafe { (self.s.api.decode_do)(self.decode, &p, &buf(&mut i), &mut buf(&mut o)); } }
    pub fn answer(&mut self, a: &Answer, x: &[f32; N], out: &mut [[f32; N]; BACK]) { let mut i = one(x); let mut o = out.each_mut().map(|c| c.as_mut_ptr()); unsafe { (self.s.api.back_do)(self.back, a, &buf(&mut i), &mut buf(&mut o), null_mut()); } }
}
impl Drop for Dome { fn drop(&mut self) { let a = &self.s.api; unsafe { if !self.decode.is_null() { (a.decode_end)(&mut self.decode); } if !self.back.is_null() { (a.back_end)(&mut self.back); } } } }

/// The houses round the player, as the rays see them: outlines with the height of the street and of the roof, and the ground.
#[derive(Default)] pub struct Town { pub houses: Vec<(f32, f32, Arc<Vec<Vec<[f32; 2]>>>)>, /** corner, how far apart, how many a side, heights */ pub ground: ([f32; 2], f32, usize, Vec<f32>) }
impl Town {
    fn mesh(&self) -> (Vec<P3>, Vec<[i32; 3]>, Vec<i32>) {
        let (mut v, mut t, mut m) = (Vec::new(), Vec::new(), Vec::new()); let p = |x: f32, y: f32, z: f32| P3 { x, y, z };
        for (lo, hi, rings) in &self.houses { let mut flat: Vec<f32> = Vec::new(); let mut holes = Vec::new(); let o = v.len() as i32; for l in rings.iter() { let (n, s) = (l.len() as i32, v.len() as i32); if n < 3 { continue; } if !flat.is_empty() { holes.push(flat.len() / 2); } flat.extend(l.iter().flatten()); for q in l { v.push(p(q[0], *lo, q[1])); v.push(p(q[0], *hi, q[1])); } for i in 0..n { let j = (i + 1) % n; let (a, b) = (s + 2 * i, s + 2 * j); t.push([a, b, b + 1]); t.push([a, b + 1, a + 1]); } } for q in earcutr::earcut(&flat, &holes, 2).unwrap_or_default().chunks_exact(3) { t.push([0, 1, 2].map(|k| o + 2 * q[k] as i32 + 1)); } } m.resize(t.len(), 0);
        let (c, d, k, h) = &self.ground; let k = *k; if k > 1 && h.len() == k * k { let o = v.len() as i32; for i in 0..k { for j in 0..k { v.push(p(c[0] + i as f32 * d, h[i * k + j], c[1] + j as f32 * d)); } } for i in 0..k as i32 - 1 { for j in 0..k as i32 - 1 { let (a, b) = (o + i * k as i32 + j, o + (i + 1) * k as i32 + j); t.push([a, a + 1, b]); t.push([b, a + 1, b + 1]); } } m.resize(t.len(), 1); } (v, t, m)
    }
}
/// Something that sounds: which, where, how wide it is, and which way it faces, if it has a front.
#[derive(Clone, Copy)] pub struct Mouth { pub id: u64, pub at: Vec3, pub wide: f32, pub face: Option<f32> }
/// How much of it is in sight, 0 to 1, what the walls let through, and how much is lost because it faces away.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Heard { pub seen: f32, pub through: [f32; 3], pub face: f32 }
impl Heard { pub const CLEAR: Heard = Heard { seen: 1.0, through: [1.0; 3], face: 1.0 }; }

/// Rays through the town. One of these looks for what stands between the ear and each sound, another for what comes back from the houses; each has a thread of its own.
pub struct Rays { s: Arc<Steam>, embree: H, scene: H, sim: H, sources: Vec<H>, back: bool, kind: i32 }
unsafe impl Send for Rays {}
impl Rays {
    /// How many sounds are looked for at once.
    pub const MOST: usize = 64;
    pub fn new(s: &Arc<Steam>, back: bool) -> Result<Rays, String> {
        let a = &s.api; let mut q = Rays { s: s.clone(), embree: null_mut(), scene: null_mut(), sim: null_mut(), sources: Vec::new(), back, kind: 0 }; unsafe {
            if (a.embree)(s.ctx, null_mut(), &mut q.embree) == 0 && !q.embree.is_null() { q.kind = 1; } let n = if back { 1 } else { Rays::MOST }; let flag = if back { 2 } else { 1 };
            let c = (a.sim)(s.ctx, &SimSettings { flags: flag, scene: q.kind, reflect: 0, seen: 24, rays: 2048, spread: 64, long: TAIL, order: 1, sources: n as i32, threads: 1, batch: 16, vis: 1, rate: RATE, frame: N as i32, devices: [null_mut(); 3] }, &mut q.sim); made(c, q.sim, "rays")?;
            q.town(&Town::default())?; for _ in 0..n { let mut h = null_mut(); let c = (a.source)(q.sim, &flag, &mut h); made(c, h, "source")?; (a.source_add)(h, q.sim); q.sources.push(h); } (a.sim_done)(q.sim); } Ok(q)
    }
    /// Other houses.
    pub fn town(&mut self, t: &Town) -> Result<(), String> { let a = &self.s.api; let (mut v, mut tri, mut m) = t.mesh(); if tri.is_empty() { v = vec![P3 { x: 0.0, y: -900.0, z: 0.0 }, P3 { x: 1.0, y: -900.0, z: 0.0 }, P3 { x: 0.0, y: -900.0, z: 1.0 }]; tri = vec![[0, 1, 2]]; m = vec![1]; }
        // plaster, brick, windows and balconies; and paving with cars and trees on it
        let stuff = [Material { absorbs: [0.10, 0.14, 0.20], scatters: 0.35, lets: [0.16, 0.05, 0.015] }, Material { absorbs: [0.06, 0.12, 0.22], scatters: 0.45, lets: [0.0; 3] }];
        unsafe { let mut scene = null_mut(); let c = (a.scene)(self.s.ctx, &SceneSettings { kind: self.kind, calls: [null_mut(); 4], data: null_mut(), embree: self.embree, radeon: null_mut() }, &mut scene); made(c, scene, "scene")?; let mut mesh = null_mut(); let c = (a.mesh)(scene, &MeshSettings { nv: v.len() as i32, nt: tri.len() as i32, nm: 2, v: v.as_ptr(), t: tri.as_ptr(), which: m.as_ptr(), m: stuff.as_ptr() }, &mut mesh); if let Err(e) = made(c, mesh, "houses") { (a.scene_end)(&mut scene); return Err(e); }
            (a.mesh_add)(mesh, scene); (a.scene_done)(scene); (a.mesh_end)(&mut mesh); (a.sim_scene)(self.sim, scene); (a.sim_done)(self.sim); if !self.scene.is_null() { (a.scene_end)(&mut self.scene); } self.scene = scene; } Ok(()) }
    fn inputs(&self, m: &Mouth) -> Inputs { let q = Quat::from_rotation_y(-m.face.unwrap_or(0.0)); Inputs { flags: if self.back { 2 } else { 1 }, direct: 8 | 16 | if m.face.is_some() { 4 } else { 0 }, source: Axes::of(m.at, q), far: Model { kind: 0, k: [1.0], call: null_mut(), data: null_mut(), dirty: 0 }, air: Model { kind: 0, k: [0.0; 3], call: null_mut(), data: null_mut(), dirty: 0 }, face: Face { weight: 0.42, power: 1.0, call: null_mut(), data: null_mut() }, how: 1, radius: m.wide, samples: 24, reverb: [1.0; 3], hybrid: [1.0, 0.25], baked: 0, which: [0; 6], probes: null_mut(), vis: [0.0; 3], order: 1, check: 0, other: 0, through: 4, bend: null_mut() } }
    fn from(&self, ear: Vec3, head: Quat) { let p = Shared { ear: Axes::of(ear, head), rays: 2048, bounces: 12, long: TAIL, order: 1, near: 1.0, call: null_mut(), data: null_mut() }; unsafe { (self.s.api.sim_shared)(self.sim, if self.back { 2 } else { 1 }, &p); } }
    fn out(&self, h: H) -> Outputs { let mut o: Outputs = unsafe { std::mem::zeroed() }; unsafe { (self.s.api.source_out)(h, if self.back { 2 } else { 1 }, &mut o); } o }
    /// What stands between the ear and each of them.
    pub fn look(&mut self, ear: Vec3, head: Quat, l: &[Mouth]) -> Vec<(u64, Heard)> { let a = &self.s.api; let l = &l[..l.len().min(self.sources.len())]; self.from(ear, head); for (i, h) in self.sources.iter().enumerate() { let mut q = self.inputs(l.get(i).unwrap_or(&Mouth { id: 0, at: ear, wide: 0.5, face: None })); if i >= l.len() { q.direct = 0; } unsafe { (a.source_in)(*h, 1, &q); } } unsafe { (a.sim_direct)(self.sim); }
        l.iter().zip(&self.sources).map(|(m, h)| { let d = self.out(*h).direct; /* round a corner some of it always comes, which rays do not see */ let least = [0.34, 0.15, 0.05]; (m.id, Heard { seen: d.seen.clamp(0.0, 1.0), through: std::array::from_fn(|k| d.through[k].clamp(least[k], 1.0)), face: if m.face.is_some() { d.face.clamp(0.3, 1.0) } else { 1.0 } }) }).collect() }
    /// What the houses would answer to a sound at the ear. It takes some hundredths of a second.
    pub fn answer(&mut self, ear: Vec3, head: Quat) -> Answer { let h = self.sources[0]; self.from(ear, head); let q = self.inputs(&Mouth { id: 0, at: ear, wide: 0.5, face: None }); unsafe { (self.s.api.source_in)(h, 2, &q); (self.s.api.sim_back)(self.sim); } let mut r = self.out(h).back; r.kind = 0; r.channels = BACK as i32; r.size = (TAIL * RATE as f32) as i32; r }
}
impl Drop for Rays { fn drop(&mut self) { let a = &self.s.api; unsafe { for h in &mut self.sources { (a.source_end)(h); } if !self.sim.is_null() { (a.sim_end)(&mut self.sim); } if !self.scene.is_null() { (a.scene_end)(&mut self.scene); } if !self.embree.is_null() { (a.embree_end)(&mut self.embree); } } } }

#[cfg(test)]
mod tests {
    use super::*;
    fn strength(v: &[f32]) -> f32 { (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt() }
    fn noise(k: usize) -> [f32; N] { std::array::from_fn(|i| crate::world::hash((k * N + i) as i32, 9) - 0.5) }
    /// Left is left, behind is not in front, a wall is in the way, and a street answers.
    #[test] fn a_head_in_a_street() {
        let Ok(s) = Steam::load(&format!("{}/assets", env!("CARGO_MANIFEST_DIR"))) else { eprintln!("no Steam Audio here: nothing checked"); return };
        let ear = |dir: Vec3| { let mut w = Way::new(&s).unwrap(); let mut o = [[0.0; N]; 2]; let mut v = [Vec::new(), Vec::new()]; for k in 0..20 { w.hear(dir, 1.0, &noise(k), &mut o); for c in 0..2 { v[c].extend(o[c]); } } v }; let (l, r, f, b) = (ear(Vec3::NEG_X), ear(Vec3::X), ear(Vec3::NEG_Z), ear(Vec3::Z)); assert!(strength(&l[0]) > 1.5 * strength(&l[1]) && strength(&r[1]) > 1.5 * strength(&r[0])); let d: Vec<f32> = f[0].iter().zip(&b[0]).map(|(a, b)| a - b).collect(); assert!(strength(&d) > 0.3 * strength(&f[0]));
        // the same through the sound that is all round, with the head turned to the east: what is in the north is on the left
        let (mut w, mut m) = (Way::new(&s).unwrap(), Dome::new(&s).unwrap()); let (mut x, mut o) = ([[0.0; N]; ROUND], [[0.0; N]; 2]); let mut v = [Vec::new(), Vec::new()]; let head = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2); for k in 0..20 { x = [[0.0; N]; ROUND]; w.place(Vec3::NEG_Z, &noise(k), &mut x); m.hear(head, true, &mut x, &mut o); for c in 0..2 { v[c].extend(o[c]); } } assert!(strength(&v[0]) > 1.2 * strength(&v[1]));
        let house = |x0: f32, x1: f32| (0.0, 20.0, Arc::new(vec![vec![[x0, -60.0], [x1, -60.0], [x1, 60.0], [x0, 60.0]]])); let town = Town { houses: vec![house(-16.0, -6.0), house(6.0, 16.0)], ground: ([-40.0, -80.0], 160.0, 2, vec![0.0; 4]) }; let e = Vec3::new(0.0, 1.7, 0.0); let mut q = Rays::new(&s, false).unwrap(); q.town(&town).unwrap();
        let at = |x: f32, face| Mouth { id: x as i64 as u64, at: Vec3::new(x, 1.5, -10.0), wide: 1.0, face }; let l = q.look(e, Quat::IDENTITY, &[at(2.0, None), at(25.0, None), at(2.0, Some(0.0)), at(2.0, Some(std::f32::consts::PI))]); assert!(l[0].1.seen > 0.9 && l[1].1.seen < 0.1 && l[1].1.through[2] < 0.3, "{l:?}"); assert!(l[3].1.face > l[2].1.face + 0.2, "{l:?}");
        let mut tail = |t: &Town| { let mut q = Rays::new(&s, true).unwrap(); q.town(t).unwrap(); let a = q.answer(e, Quat::IDENTITY); let mut m = Dome::new(&s).unwrap(); let mut o = [[0.0; N]; BACK]; let mut v = Vec::new(); for k in 0..60 { m.answer(&a, &if k < 4 { noise(k) } else { [0.0; N] }, &mut o); v.extend(o[0]); } strength(&v) }; let (street, open) = (tail(&town), tail(&Town::default())); assert!(street > 1e-4 && street > 20.0 * open, "{street} {open}");
    }
}
