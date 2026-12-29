// The game itself: what is loaded round the rider, what a key does, and what one frame shows.
use crate::bike::{self, damp, Bike, Input};
use crate::cell::{self, Built, Ctx, Names, CARS};
use crate::hud::{Letters, Pen, SHEET};
use crate::life::{Life, KINDS};
use crate::models::{blob_tree, hex, nm, rgba, Inst, Library, V};
use crate::render::{Camera, Crowd, Gpu, HudV, Light, View, REACH};
use crate::town;
use crate::world::{cell_of, light_state, Key, Land, Net, Streets, CELL};
use glam::{EulerRot, Mat3, Mat4, Vec3};
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc, Mutex};
use winit::keyboard::KeyCode;

pub struct Hour { pub id: &'static str, name: &'static str, az: f32, el: f32, sun: u32, si: f32, zen: u32, hor: u32, glow: u32, amb: f32, exp: f32, cloud: f32, night: f32, fog: f32 }
pub const HOURS: [Hour; 4] = [
    Hour { id: "morning", name: "Morning", az: 103.0, el: 20.0, sun: 0xffe3c0, si: 2.25, zen: 0x3f78bb, hor: 0xc6dbe8, glow: 0xffe0b4, amb: 1.0, exp: 1.12, cloud: 0.5, night: 0.0, fog: 0.00013 },
    Hour { id: "noon", name: "Midday", az: 192.0, el: 54.0, sun: 0xfff6ea, si: 2.6, zen: 0x2f6cb8, hor: 0xb9d3e8, glow: 0xfff3dd, amb: 1.0, exp: 1.0, cloud: 0.52, night: 0.0, fog: 0.000085 },
    Hour { id: "golden", name: "Golden hour", az: 292.0, el: 9.0, sun: 0xffb974, si: 2.9, zen: 0x466fa6, hor: 0xe8c9a8, glow: 0xffb673, amb: 1.15, exp: 1.2, cloud: 0.46, night: 0.1, fog: 0.00016 },
    Hour { id: "night", name: "Night", az: 140.0, el: 38.0, sun: 0x8fa6d8, si: 0.13, zen: 0x080d1c, hor: 0x2b2b3a, glow: 0x4a4458, amb: 1.0, exp: 2.2, cloud: 0.5, night: 1.0, fog: 0.00014 },
];
fn light(h: &Hour) -> Light { let (a, e) = (h.az.to_radians(), h.el.to_radians()); let c = |v: u32, k: f32| hex(v).map(|q| q * k); Light { sun: Vec3::new(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos()), sunc: c(h.sun, h.si), zen: c(h.zen, h.amb), hor: c(h.hor, h.amb), glow: c(h.glow, 1.0), night: h.night, fog: h.fog, exposure: h.exp, cloud: h.cloud } }

struct Mark { name: String, about: String, at: [f32; 3], r: f32, far: Option<usize>, id: String }
struct Loaded { puts: Vec<cell::Put>, lamps: Vec<[f32; 3]> }
enum Job { Cell(Key), Mark(usize) }
enum Done { Cell(Key, Option<Box<Built>>), Mark(usize, Option<Box<Library>>) }
/// How a model is thinned out with distance: metres to the full shape, to the plain one, and what stands in for it after that.
#[derive(Clone, Copy)] struct Lod { mesh: [usize; 2], near: f32, far: f32, then: Option<(usize, f32, f32, f32)>, r: f32, h: f32 }

pub struct Game {
    pub gpu: Option<Gpu>, pub bike: Bike, pub keys: HashSet<KeyCode>, pub held: bool, pub hour: usize,
    dir: String, assets: String, lib: Library, lods: Vec<Lod>, streets: Streets, land: Arc<Land>, exist: HashSet<Key>, cells: HashMap<Key, Loaded>, asked: HashSet<Key>, asked_marks: HashSet<usize>, jobs: mpsc::Sender<Job>, done: Mutex<mpsc::Receiver<Done>>, waiting: Vec<Done>,
    marks: Vec<Mark>, seen: HashSet<usize>, starts: Vec<(String, f32, f32, f32)>, at_start: usize, life: Life, crowd: Crowd, letters: Letters, hud: Vec<HudV>,
    light: Light, time: f64, hop: bool, look: f32, fov: f32, cam: Camera, map: Option<[f32; 3]>, help: bool, bare: bool, dragged: f32, fps: f32, slow: f32, note: Option<(String, String, f32)>, place: (String, String), place_t: f32, holes: Vec<(Vec<[f32; 2]>, [f32; 4])>, stat: [usize; 2], work: f32, built: usize, pub level: Option<u8>, pub rays: bool, pub inspect: bool, now: u8, heavy: f32, met: Vec<(usize, Inst, u8)>,
    people: Vec<[usize; 14]>, cars: Vec<[usize; 2]>, cyclist: Vec<[usize; 2]>, lens: [usize; 3], semafor: u16, ride: Ride,
}
struct Part { v: Vec<V>, i: Vec<u32> }
struct Ride { parts: Vec<Part>, frames: Vec<Part> }

fn holes(c: &serde_json::Value) -> Vec<(Vec<[f32; 2]>, [f32; 4])> {
    let mut out = Vec::new(); for m in c["marks"].as_array().into_iter().flatten() { let f = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32; for r in m["covers"].as_array().into_iter().flatten() { let r: Vec<[f32; 2]> = r.as_array().into_iter().flatten().map(|q| [q[0].as_f64().unwrap_or(0.0) as f32 + f("x"), q[1].as_f64().unwrap_or(0.0) as f32 + f("z")]).collect(); if r.len() < 3 { continue; } let b = r.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]); out.push((r, b)); } } out
}
/// A box standing on the ground, for lenses and for cars too far away to count wheels.
fn boxes(l: &[([f32; 3], [f32; 3], u32, [f32; 3])]) -> (Vec<V>, Vec<u32>) {
    let (mut v, mut i) = (Vec::new(), Vec::new()); for (c, s, mat, col) in l { for a in 0..3 { for d in [-1.0f32, 1.0] { let mut n = [0.0; 3]; n[a] = d; let (b, e) = ((a + 1) % 3, (a + 2) % 3); let o = v.len() as u32; for (p, q) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let mut w = *c; w[a] += d * s[a]; w[b] += p * s[b]; w[e] += q * s[e]; v.push(V { pos: w, nm: nm(n, *mat), col: rgba(*col, 1.0), uv: 0 }); } i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); } } } (v, i)
}

impl Game {
    pub fn load(dir: &str, assets: &str) -> Result<Game, String> {
        let t0 = std::time::Instant::now(); let net = Arc::new(Net::load(dir)?); let land = Arc::new(Land::load(&format!("{dir}/land.json"))?);
        let city: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{assets}/city.json")).map_err(|e| format!("{assets}/city.json: {e}. Run: node volta-rs/bake/bake.mjs"))?).map_err(|e| e.to_string())?;
        let mut lib = Library::default(); for i in 0..6 { lib.read(&format!("{assets}/small-{i}.bin"), "")?; }
        let mut list: Vec<String> = lib.names().filter_map(|n| n.strip_suffix("/0")).filter(|n| !n.starts_with("ride:")).map(String::from).collect(); list.sort(); let names = Names::new(list); let semafor = names.of("semafor").unwrap_or(u16::MAX);
        let strings = |k: &str| -> Vec<Option<String>> { lib.heads[0][k].as_array().into_iter().flatten().map(|v| v.as_str().map(String::from)).collect() };
        let trees: Vec<String> = strings("trees").into_iter().map(|t| t.unwrap_or_default()).collect(); let plants = strings("plants"); let size = lib.heads[0]["size"].clone();
        let (v, i) = blob_tree(); lib.add("blob", &v, &i); let blob = lib.find("blob").unwrap();
        let (v, i) = boxes(&[([0.0, 0.58, 0.0], [0.86, 0.32, 0.5], 9, [0.8; 3]), ([0.0, 1.12, 0.03], [0.7, 0.26, 0.26], 4, [0.05; 3]), ([0.0, 0.2, 0.0], [0.8, 0.2, 0.42], 0, [0.01; 3])]); lib.add("far car", &v, &i); let far_car = lib.find("far car").unwrap();
        let lens = [("red", 3.14, [1.0, 0.05, 0.03]), ("amber", 2.86, [1.0, 0.42, 0.03]), ("green", 2.58, [0.05, 0.9, 0.35])].map(|(n, y, c)| { let (v, i) = boxes(&[([0.0, y, -0.272], [0.075, 0.075, 0.03], 6, c)]); lib.add(n, &v, &i); lib.find(n).unwrap() });
        let lods = names.list.iter().map(|n| { let m = lib.pair(n).unwrap(); let q = lib.mesh[m[0]]; let mut l = Lod { mesh: m, near: 16.0 + q.r * 5.0, far: (30.0 + q.h.max(q.r) * 45.0).min(260.0), then: None, r: q.r, h: q.h };
            if trees.contains(n) { let s = &size[n]; let (h, r) = (s[0].as_f64().unwrap_or(8.0) as f32, s[1].as_f64().unwrap_or(3.0) as f32); l.near = 42.0; l.far = 150.0; l.then = Some((blob, r / 0.36, h, 1400.0)); }
            if let Some(c) = CARS.iter().find(|c| c.0 == n) { l.near = 16.0; l.far = 120.0; l.then = Some((far_car, c.2, q.h / 1.4, 420.0)); } if n == "moto_parked" { l.near = 12.0; l.far = 90.0; } if n.starts_with("fanal") { l.near = 45.0; l.far = 380.0; } l }).collect();
        lib.read(&format!("{assets}/people.bin"), "")?; let who = lib.heads.last().unwrap()["who"].clone(); let mut speeds = Vec::new(); let mut people = Vec::new();
        for w in who.as_array().into_iter().flatten() { let n = w["name"].as_str().unwrap_or(""); speeds.push(w["speed"].as_f64().unwrap_or(1.3) as f32); let f = |p: usize, d: usize| lib.find(&format!("{n}/{p}/{d}")).ok_or(format!("people.bin lacks {n}/{p}/{d}")); let mut a = [0; 14]; for p in 0..9 { a[p] = f(p, 1)?; } for (k, p) in [0, 2, 4, 6, 8].into_iter().enumerate() { a[9 + k] = f(p, 2)?; } people.push(a); }
        for i in 0..6 { lib.read(&format!("{assets}/marks-far-{i}.bin"), "far:")?; }
        let find = |n: &str| lib.pair(n).ok_or(format!("the models lack {n}")); let cyclist = (0..16).map(|i| find(&format!("cyclist/{i}"))).collect::<Result<Vec<_>, _>>()?; let cars = KINDS.iter().map(|k| if k.id == "cyclist" { Ok(cyclist[0]) } else { find(k.id) }).collect::<Result<Vec<_>, _>>()?;
        let part = |m: usize| { let r = lib.mesh[m]; let i: Vec<u32> = lib.i[r.io as usize..(r.io + r.n) as usize].to_vec(); let n = i.iter().max().map_or(0, |n| *n as usize + 1); Part { v: lib.v[r.vo as usize..r.vo as usize + n].to_vec(), i } };
        let mut parts = Vec::new(); for n in ["body", "fork", "front", "rear", "crank"] { parts.push(part(lib.find(&format!("ride:{n}")).ok_or("the models lack ride:")?)); } for n in ["arms", "hands"] { if let Some(m) = lib.find(&format!("ride:{n}")) { parts.push(part(m)); } }
        let ride = Ride { parts, frames: cyclist.iter().map(|m| part(m[0])).collect() };
        let holes = holes(&city); let n3 = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32; let mut streets = Streets::new(net.clone()); let mut marks = Vec::new();
        for m in city["marks"].as_array().into_iter().flatten() { let id = m["id"].as_str().unwrap_or("").to_string(); let (x, z) = (n3(&m["x"]), n3(&m["z"])); let far = lib.find(&format!("far:{id}")); for r in m["solid"].as_array().into_iter().flatten() { let r: Vec<[f32; 2]> = r.as_array().into_iter().flatten().map(|q| [n3(&q[0]) + x, n3(&q[1]) + z]).collect(); for k in 0..r.len() { let (a, b) = (r[k], r[(k + 1) % r.len()]); streets.walls.add((i32::MAX, 0), [a[0], a[1], b[0], b[1]], a[0], a[1], b[0], b[1]); } }
            marks.push(Mark { name: m["name"].as_str().unwrap_or("").into(), about: m["about"].as_str().unwrap_or("").into(), at: [x, land.height(x, z) + n3(&m["y"]), z], r: far.map_or(40.0, |f| lib.mesh[f].r), far, id }); }
        let hidden = city["hidden"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_array().into_iter().flatten().map(|i| i.as_u64().unwrap_or(0) as u32).collect())).collect();
        let starts: Vec<_> = city["starts"].as_array().into_iter().flatten().map(|s| (s["name"].as_str().unwrap_or("").to_string(), n3(&s["x"]), n3(&s["z"]), n3(&s["yaw"]))).collect();
        let ctx = Arc::new(Ctx { dir: dir.into(), net: net.clone(), land: land.clone(), hidden, names, trees, plants }); let (jobs, r) = mpsc::channel::<Job>(); let (tx, done) = mpsc::channel(); let r = Arc::new(Mutex::new(r)); let paths: Arc<Vec<String>> = Arc::new(marks.iter().map(|m| format!("{assets}/marks/{}.bin", m.id)).collect());
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(2, 6) { let (c, r, tx, paths) = (ctx.clone(), r.clone(), tx.clone(), paths.clone()); std::thread::spawn(move || loop { let j = { r.lock().unwrap().recv() }; let d = match j { Err(_) => return, Ok(Job::Cell(k)) => Done::Cell(k, std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cell::build(&c, k))).ok().flatten().map(Box::new)), Ok(Job::Mark(i)) => { let mut l = Library::default(); Done::Mark(i, l.read(&paths[i], "").ok().map(|_| Box::new(l))) } }; if tx.send(d).is_err() { return; } }); }
        let font = std::fs::read(format!("{assets}/font.ttf")).map_err(|e| format!("font: {e}"))?; let letters = Letters::new(&font)?; let n = lib.mesh.len(); let bike = Bike::default();
        let mut g = Game { gpu: None, bike, keys: HashSet::new(), held: false, hour: 0, dir: dir.into(), assets: assets.into(), lib, lods, streets, land, exist: town::cells_of(dir), cells: HashMap::new(), asked: HashSet::new(), asked_marks: HashSet::new(), jobs, done: Mutex::new(done), waiting: Vec::new(), marks, seen: HashSet::new(), starts, at_start: 0, life: Life::new(speeds), crowd: Crowd::new(n), letters, hud: Vec::new(), light: light(&HOURS[0]), time: 0.0, hop: false, look: 0.0, fov: 60.0, cam: Camera { pos: Vec3::ZERO, yaw: 0.0, pitch: 0.0, roll: 0.0, fov: 60.0 }, map: None, help: true, bare: false, dragged: 0.0, fps: 0.0, slow: 0.0, note: None, place: Default::default(), place_t: 0.0, holes, stat: [0; 2], work: 0.0, built: 0, level: None, rays: true, inspect: false, now: 0, heavy: 0.0, met: Vec::new(), people, cars, cyclist, lens, semafor, ride };
        g.start(0); println!("Loaded in {:.1} s", t0.elapsed().as_secs_f32()); Ok(g)
    }
}

const LEVELS: [&str; 3] = ["off", "low", "high"];
const WINDOW: i32 = 2; // cells to every side of the rider's own
impl Game {
    pub fn open(&mut self, i: &wgpu::Instance, s: Option<&wgpu::Surface<'static>>, size: [u32; 2]) -> Result<wgpu::Adapter, String> {
        let mut solid: HashSet<usize> = self.lods.iter().flat_map(|l| [Some(l.mesh[1]), l.then.map(|t| t.0)]).flatten().collect(); solid.extend(self.people.iter().flat_map(|p| p[9..].to_vec())); solid.extend(self.cars.iter().chain(&self.cyclist).map(|m| m[1])); solid.extend(self.marks.iter().filter_map(|m| m.far)); let mut solid: Vec<usize> = solid.into_iter().collect(); solid.sort(); let leaf = std::fs::read(format!("{}/leaf.rgba", self.assets)).map_err(|e| format!("leaf.rgba: {e}"))?;
        let (far, gpu) = std::thread::scope(|t| { let f = t.spawn(|| town::load(&self.dir, &self.assets, &self.land, &self.holes)); let g = pollster::block_on(Gpu::new(i, s, None, size, self.rays, &solid, &self.lib, &leaf, (&self.letters.sheet, SHEET))); (f.join(), g) });
        let far = far.map_err(|_| "the far city could not be read")??; let (mut gpu, a) = gpu?; gpu.set_town(&far.boxes, far.runs); gpu.set_land(&far.v, &far.i, far.land); gpu.inspect = self.inspect; self.now = self.level.unwrap_or(match a.get_info().device_type { wgpu::DeviceType::DiscreteGpu => 2, wgpu::DeviceType::Cpu => 0, _ => 1 }); println!("Light: {}, {}", LEVELS[self.now as usize], if gpu.casts() { "cast with rays" } else { "looked for in the picture" }); self.gpu = Some(gpu); self.lib.v = Vec::new(); self.lib.i = Vec::new(); Ok(a)
    }
    pub fn snap_light(&mut self) { self.light = light(&HOURS[self.hour]); }
    pub fn start(&mut self, n: usize) { if self.starts.is_empty() { return; } self.at_start = n % self.starts.len(); let (name, x, z, yaw) = self.starts[self.at_start].clone(); self.go_to(x, z, yaw); self.note = Some((name, String::new(), 4.0)); }
    /// Puts the rider on the nearest street, facing about the way asked for.
    pub fn go_to(&mut self, x: f32, z: f32, yaw: f32) {
        let (mut p, mut a) = ([x, z], yaw); if let Some(q) = self.streets.net.nearest(x, z, 300.0, 6) { let n = &self.streets.net; let one = n.one[q.e as usize]; let f = q.at.dx * yaw.sin() - q.at.dz * yaw.cos() >= 0.0 || one; let w = if f { 1.0 } else { -1.0 }; let k = if one { 0.0 } else { (n.w[q.e as usize] / 4.0).min(2.5) }; let (dx, dz) = (q.at.dx * w, q.at.dz * w); p = [q.at.x - dz * k, q.at.z + dx * k]; a = dx.atan2(-dz); }
        self.bike.place(p[0], p[1], a, &self.streets, &self.land); self.look = 0.0; self.life.cars.clear(); self.life.peds.clear();
    }
    /// Asks for the cells round the rider, takes in what is ready, and lets go of what lies far behind. Everything at once if `all`.
    fn stream(&mut self, all: bool) {
        let (cx, cz) = (cell_of(self.bike.x), cell_of(self.bike.z)); let (bx, bz) = (self.bike.x, self.bike.z);
        let mut want: Vec<Key> = (-WINDOW..=WINDOW).flat_map(|a| (-WINDOW..=WINDOW).map(move |b| (cx + a, cz + b))).filter(|k| self.exist.contains(k) && !self.cells.contains_key(k) && !self.asked.contains(k)).collect();
        want.sort_by(|a, b| { let d = |k: &Key| ((k.0 as f32 + 0.5) * CELL - bx).hypot((k.1 as f32 + 0.5) * CELL - bz); d(a).total_cmp(&d(b)) }); for k in want { self.asked.insert(k); let _ = self.jobs.send(Job::Cell(k)); }
        if let Some(gpu) = &mut self.gpu { for (i, m) in self.marks.iter().enumerate() { let d = (m.at[0] - bx).hypot(m.at[2] - bz) - m.r; if d < 170.0 && !self.asked_marks.contains(&i) { self.asked_marks.insert(i); let _ = self.jobs.send(Job::Mark(i)); } else if d > 260.0 && gpu.drop_mark(i) { self.asked_marks.remove(&i); } } }
        { let r = self.done.lock().unwrap(); while let Ok(d) = r.try_recv() { self.waiting.push(d); } }
        for _ in 0..if all { self.waiting.len() } else { 1 } { if self.waiting.is_empty() { break; } match self.waiting.remove(0) {
            Done::Mark(i, l) => if let (Some(l), Some(g)) = (l, &mut self.gpu) { g.add_mark(i, &l, self.marks[i].at); },
            Done::Cell(k, None) => { eprintln!("cell {}_{} could not be built", k.0, k.1); self.exist.remove(&k); self.asked.remove(&k); }
            Done::Cell(k, Some(mut b)) => { self.built += 1; self.asked.remove(&k); if (k.0 - cx).abs() > WINDOW + 1 || (k.1 - cz).abs() > WINDOW + 1 { continue; } if let Some(g) = &mut self.gpu { g.add_cell(&mut b); } for w in &b.solid { self.streets.walls.add(k, *w, w[0], w[1], w[2], w[3]); } for p in &b.posts { self.streets.posts.add(k, *p, p[0], p[1], p[0], p[1]); } self.streets.rasters.extend(b.rasters.drain(..)); self.cells.insert(k, Loaded { puts: std::mem::take(&mut b.puts), lamps: std::mem::take(&mut b.lamps) }); }
        } }
        let old: Vec<Key> = self.cells.keys().copied().filter(|k| (k.0 - cx).abs() > WINDOW + 1 || (k.1 - cz).abs() > WINDOW + 1).collect(); for k in old.into_iter().take(1) { self.cells.remove(&k); self.streets.walls.drop_tag(k); self.streets.posts.drop_tag(k); for a in 0..2 { for b in 0..2 { self.streets.rasters.remove(&(k.0 * 2 + a, k.1 * 2 + b)); } } if let Some(g) = &mut self.gpu { g.drop_cell(&k); } }
    }
    pub fn wait_for_city(&mut self) { let t = std::time::Instant::now(); loop { self.stream(true); if self.asked.is_empty() && self.waiting.is_empty() && self.gpu.as_ref().is_none_or(|g| self.asked_marks.iter().all(|m| g.marks.contains_key(m))) { break; } if t.elapsed().as_secs() > 60 { eprintln!("the city is not complete after a minute"); break; } std::thread::sleep(std::time::Duration::from_millis(3)); } if t.elapsed().as_millis() > 20 { println!("{} cells in {:.2} s", self.cells.len(), t.elapsed().as_secs_f32()); } }

    // ---------- keys and mouse
    pub fn close(&mut self) -> bool { self.map.take().is_some() || std::mem::take(&mut self.help) }
    pub fn press(&mut self, c: KeyCode) { match c {
        KeyCode::Space => self.hop = true, KeyCode::KeyV => self.bike.view = 1 - self.bike.view, KeyCode::KeyR => { let b = &self.bike; let (x, z, y) = (b.x, b.z, b.yaw); self.go_to(x, z, y); }
        KeyCode::KeyT => { self.hour = (self.hour + 1) % HOURS.len(); self.note = Some((HOURS[self.hour].name.into(), String::new(), 2.0)); } KeyCode::KeyM => self.map = if self.map.is_some() { None } else { Some([self.bike.x, self.bike.z, 0.35]) },
        KeyCode::KeyN => self.start(self.at_start + 1), KeyCode::KeyB => self.start(self.at_start + self.starts.len() - 1), KeyCode::F1 => self.help = !self.help, KeyCode::KeyL => { self.now = (self.now + 1) % 3; self.level = Some(self.now); self.note = Some((format!("Light: {}", LEVELS[self.now as usize]), String::new(), 2.0)); } KeyCode::KeyH => self.bare = !self.bare, _ => {} } if !matches!(c, KeyCode::F1) { if matches!(c, KeyCode::KeyW | KeyCode::ArrowUp) { self.help = false; } } }
    pub fn click(&mut self) { self.dragged = 0.0; }
    pub fn wheel(&mut self, d: f32) { if let Some(m) = &mut self.map { m[2] = (m[2] * 1.2f32.powf(d)).clamp(0.03, 4.0); } }
    pub fn drag(&mut self, dx: f32, dy: f32) { self.dragged += dx.abs() + dy.abs(); if let Some(m) = &mut self.map { m[0] -= dx / m[2]; m[1] -= dy / m[2]; } else { self.look = (self.look + dx * 0.0042).clamp(-3.1, 3.1); self.bike.cam_pitch = (self.bike.cam_pitch - dy * 0.0034).clamp(-1.0, 1.1); } }
    pub fn travel(&mut self, x: f32, y: f32) { if self.dragged > 6.0 { return; } let (Some(m), Some(g)) = (self.map, &self.gpu) else { return }; let (wx, wz) = (m[0] + (x - g.size[0] as f32 / 2.0) / m[2], m[1] + (y - g.size[1] as f32 / 2.0) / m[2]); if self.streets.net.nearest(wx, wz, 300.0, 6).is_some() { let yaw = self.bike.yaw; self.go_to(wx, wz, yaw); self.map = None; } }
    fn input(&mut self) -> Input { let k = |c: &[KeyCode]| self.map.is_none() && c.iter().any(|c| self.keys.contains(c)); use KeyCode::*; Input { go: k(&[KeyW, ArrowUp]), brake: k(&[KeyS, ArrowDown]), left: k(&[KeyA, ArrowLeft]), right: k(&[KeyD, ArrowRight]), sprint: k(&[ShiftLeft, ShiftRight]), skid: k(&[KeyC]), back: k(&[KeyQ]), hop: std::mem::take(&mut self.hop) } }

    pub fn tick(&mut self, raw: f32) {
        let t0 = std::time::Instant::now(); let dt = raw.clamp(1e-4, 0.05); self.time += dt as f64; self.fps = damp(self.fps, 1.0 / raw.max(1e-4), 3.0, raw.min(0.2)); self.slow = (self.slow - raw * 4.0).max(raw * 1000.0);
        self.stream(false); let i = self.input();
        // a card that cannot keep up gets simpler light, unless the player chose
        if self.level.is_none() && self.now > 0 && self.time > 8.0 { self.heavy = if self.fps < 42.0 { self.heavy + dt } else { 0.0 }; if self.heavy > 4.0 { self.heavy = 0.0; self.now -= 1; self.note = Some((format!("Light: {}", LEVELS[self.now as usize]), "The graphics card could not keep up. L changes it.".into(), 5.0)); } }
        // nobody rides into streets that are not there yet
        if self.cells.contains_key(&(cell_of(self.bike.x), cell_of(self.bike.z))) || !self.exist.contains(&(cell_of(self.bike.x), cell_of(self.bike.z))) { self.bike.update(dt, &i, &self.streets, &self.land); }
        let (fx, fz) = self.bike.fwd(); if !self.cells.is_empty() { self.life.update(dt, self.time, &self.streets, self.bike.x, self.bike.z, fx, fz); let mut p = [self.bike.x, self.bike.z]; if self.life.touch(&mut p) { self.bike.x = p[0]; self.bike.z = p[1]; self.bike.v *= (1.0 - 5.0 * dt).max(0.0); } }
        if !self.held { let back = i.back; self.look = damp(self.look, if back { 2.75 } else { 0.0 }, if back { 9.0 } else { 2.6 }, dt); self.bike.cam_pitch = damp(self.bike.cam_pitch, 0.0, 2.2, dt); }
        self.bike.cam_yaw += bike::angle_to(self.bike.cam_yaw, self.bike.yaw) * (1.0 - (-dt * 9.0).exp());
        let (p, yaw, pitch, roll, fov) = bike::camera(&mut self.bike, &self.streets, dt, self.look); self.fov = damp(self.fov, fov, if fov > self.fov { 2.4 } else { 3.6 }, dt);
        let base = self.land.height(self.bike.x, self.bike.z); let y = (base + p[1]).max(self.land.height(p[0], p[2]) + 0.45); self.cam = Camera { pos: Vec3::new(p[0], y, p[2]), yaw, pitch, roll, fov: self.fov };
        // the hour changes softly
        let to = light(&HOURS[self.hour]); let k = 1.0 - (-dt * 1.6).exp(); let l = &mut self.light; let m3 = |a: &mut [f32; 3], b: [f32; 3]| for q in 0..3 { a[q] += (b[q] - a[q]) * k; }; m3(&mut l.sunc, to.sunc); m3(&mut l.zen, to.zen); m3(&mut l.hor, to.hor); m3(&mut l.glow, to.glow); l.sun = l.sun.lerp(to.sun, k); if l.sun.y < 0.1 { l.sun.y = 0.1; } for (a, b) in [(&mut l.night, to.night), (&mut l.fog, to.fog), (&mut l.exposure, to.exposure), (&mut l.cloud, to.cloud)] { *a += (b - *a) * k; }
        self.place_t -= dt; if self.place_t < 0.0 { self.place_t = 0.4; self.place = self.streets.net.street_name(self.bike.x, self.bike.z); for (k, m) in self.marks.iter().enumerate() { if !self.seen.contains(&k) && (m.at[0] - self.bike.x).hypot(m.at[2] - self.bike.z) < m.r + 22.0 { self.seen.insert(k); self.note = Some((m.name.clone(), m.about.clone(), 9.0)); break; } } }
        if let Some(n) = &mut self.note { n.2 -= dt; if n.2 < 0.0 { self.note = None; } } self.work = t0.elapsed().as_secs_f32() * 1000.0;
    }

    /// Chooses what this frame shows and draws it.
    pub fn draw(&mut self, to: &wgpu::TextureView) {
        let t0 = std::time::Instant::now(); let mut gpu = self.gpu.take().unwrap(); let c = self.cam; let eye = c.pos; let view = View::new(&gpu.projection(&c)); let crowd = &mut self.crowd; crowd.clear(); let met = &mut self.met; met.clear(); let trace = gpu.casts() && self.now > 0; let mut lamps: Vec<(f32, [f32; 3])> = Vec::new(); let (mut shown, mut all) = (0, 0); let ahead = { let f = c.rot() * Vec3::NEG_Z; Vec3::new(f.x, 0.0, f.z).normalize_or_zero() }; let (s0, s1) = (eye + ahead * REACH[0] * 0.72, eye + ahead * REACH[1] * 0.72);
        let mut put = |near: usize, mid: usize, far: Option<usize>, i: Inst, r: f32, d: f32, ball: Vec3| { if view.ball(ball, r) { crowd.seen[0][near].push(i); shown += 1; } let p = Vec3::from(i.pos); let g = |s: Vec3, k: f32| (p.x - s.x).abs().max((p.z - s.z).abs()) < k * 1.42 + r; if d < 160.0 && g(s0, REACH[0]) { crowd.seen[1][mid].push(i); } if let Some(f) = far { if g(s1, REACH[1]) { crowd.seen[2][f].push(i); } } };
        for (k, l) in &self.cells {
            let (x0, z0) = (k.0 as f32 * CELL, k.1 as f32 * CELL); let gap = (eye.x - eye.x.clamp(x0, x0 + CELL)).hypot(eye.z - eye.z.clamp(z0, z0 + CELL));
            for q in &l.puts { let o = &self.lods[q.model as usize]; let p = Vec3::from(q.inst.pos) - eye; let d = p.length(); all += 1; if trace && d < 170.0 && (o.h > 0.9 || o.r > 0.9) && d < 25.0 + o.h.max(o.r) * 40.0 { match o.then { Some((m, sx, sy, far)) if far > 1000.0 => met.push((m, Inst { sx: sx * q.inst.sx, sy: sy * q.inst.sy, ..q.inst }, 2)), _ => met.push((o.mesh[1], q.inst, 1)) } } let size = q.inst.sx.max(q.inst.sy); if d < o.far * size.max(0.7) { let r = o.r.max(o.h * 0.5) * size; put(o.mesh[(d > o.near) as usize], o.mesh[1], (o.h > 1.0).then_some(o.mesh[1]), q.inst, r * 1.15, d, p + Vec3::Y * o.h * 0.5 * q.inst.sy); }
                else if let Some((m, sx, sy, far)) = o.then { if d < far { let (sx, sy) = (sx * q.inst.sx, sy * q.inst.sy); let i = Inst { sx, sy, ..q.inst }; put(m, m, Some(m), i, sx.max(sy * 0.5), d, p + Vec3::Y * o.h * 0.5 * q.inst.sy); } } }
            if gap < 90.0 { if self.light.night > 0.05 { for l in &l.lamps { let d = Vec3::from(*l).distance(eye + ahead * 14.0); if d < 85.0 { lamps.push((d, *l)); } } } }
        }
        let still = rgba([1.0; 3], 0.0); for l in self.cells.values() { for q in l.puts.iter().filter(|q| q.model == self.semafor) { let p = Vec3::from(q.inst.pos) - eye; let d = p.length(); if d > 260.0 { continue; } let s = light_state(crate::world::green_group(q.inst.yaw + std::f32::consts::FRAC_PI_2), self.time); let i = Inst { yaw: q.inst.yaw, tint: still, ..q.inst }; if matches!(s, 0 | 3) { crowd_push(crowd, &view, self.lens[0], i, p); } if matches!(s, 1 | 3) { crowd_push(crowd, &view, self.lens[1], i, p); } if s == 2 { crowd_push(crowd, &view, self.lens[2], i, p); } } }
        let mut put = |near: usize, mid: usize, i: Inst, r: f32, d: f32| { let p = Vec3::from(i.pos) - eye; if view.ball(p + Vec3::Y, r) { crowd.seen[0][near].push(i); } if d < 60.0 { crowd.seen[1][mid].push(i); } if d < 200.0 { crowd.seen[2][mid].push(i); } };
        for q in &self.life.cars { let k = &KINDS[q.kind]; let y = self.land.height(q.x, q.z); let p = [q.x, y, q.z]; let d = Vec3::from(p).distance(eye); let m = if k.id == "cyclist" { self.cyclist[((q.roll * 0.35).fract() * 16.0) as usize % 16] } else { self.cars[q.kind] }; let i = Inst { pos: p, yaw: q.yaw, sx: 1.0, sy: 1.0, tint: q.tint, phase: 0.5 }; if trace && d < 150.0 { met.push((m[1], i, 4)); } put(m[(d > 20.0) as usize], m[1], i, k.len * 0.6 + 1.0, d); }
        for q in &self.life.peds { let y = self.land.height(q.x, q.z) + self.streets.step(q.x, q.z); let p = [q.x, y, q.z]; let d = Vec3::from(p).distance(eye); let f = &self.people[q.who]; let walk = q.stand <= 0.0; let m = if d < 24.0 { f[if walk { (q.phase * 8.0) as usize % 8 } else { 8 }] } else { f[9 + if walk { (q.phase * 4.0) as usize % 4 } else { 4 }] }; let i = Inst { pos: p, yaw: q.yaw, sx: 1.0, sy: 1.0, tint: still, phase: 0.5 }; let far = f[9 + if walk { (q.phase * 4.0) as usize % 4 } else { 4 }]; if trace && d < 70.0 { met.push((far, i, 4)); } put(m, far, i, 1.2, d); }
        for (i, m) in self.marks.iter().enumerate() { if gpu.marks.contains_key(&i) { continue; } if let Some(f) = m.far { let d = Vec3::from(m.at).distance(eye); let q = Inst { pos: m.at, yaw: 0.0, sx: 1.0, sy: 1.0, tint: still, phase: 0.0 }; if view.ball(Vec3::from(m.at) - eye, m.r + gpu.ranges[f].h) { crowd.seen[0][f].push(q); } if d < 400.0 + m.r { crowd.seen[2][f].push(q); if trace { met.push((f, q, 1)); } } } }
        lamps.sort_by(|a, b| a.0.total_cmp(&b.0)); lamps.truncate(32); let lamps: Vec<[f32; 3]> = lamps.into_iter().map(|l| l.1).collect(); self.stat = [shown, all];
        self.hero(&mut gpu); if trace { let b = &self.bike; let f = (b.crank / std::f32::consts::TAU).rem_euclid(1.0) * 16.0; self.met.push((self.cyclist[f as usize % 16][1], Inst { pos: [b.x, self.land.height(b.x, b.z) + b.y, b.z], yaw: b.yaw, sx: 1.0, sy: 1.0, tint: still, phase: 0.5 }, 8)); } let mut hud = std::mem::take(&mut self.hud); hud.clear(); self.write(&mut hud, gpu.size, gpu.stats); gpu.draw(to, &c, &self.light, &self.crowd, &lamps, &hud, self.time as f32, &self.met, self.now); self.hud = hud; self.gpu = Some(gpu); self.work += t0.elapsed().as_secs_f32() * 1000.0;
    }

    /// The bike under the rider: parts on their joints for one's own eyes, one shape of bike and rider from behind.
    fn hero(&self, gpu: &mut Gpu) {
        let b = &self.bike; let at = [b.x, self.land.height(b.x, b.z) + b.y, b.z]; let root = Mat4::from_translation(Vec3::Y * (b.lift_now() + b.bump * 0.3)) * Mat4::from_euler(EulerRot::YXZ, -b.yaw - b.slip, b.pitch + b.tilt_now(), -b.lean); let (mut v, mut i) = (Vec::with_capacity(16000), Vec::with_capacity(60000));
        let mut add = |p: &Part, m: Mat4| { let o = v.len() as u32; let r = Mat3::from_mat4(m); v.extend(p.v.iter().map(|q| { let n = [0, 8, 16].map(|s| (q.nm >> s) as u8 as i8 as f32 / 127.0); V { pos: m.transform_point3(Vec3::from(q.pos)).to_array(), nm: nm((r * Vec3::from(n)).to_array(), q.nm >> 24), ..*q } })); i.extend(p.i.iter().map(|k| k + o)); };
        if b.view == 1 { let f = (b.crank / std::f32::consts::TAU).rem_euclid(1.0) * 16.0; add(&self.ride.frames[f as usize % 16], root); }
        else { let p = &self.ride.parts; let t = Mat4::from_translation; let rx = Mat4::from_rotation_x; let roll = -b.dist / 0.335; let fork = root * t(Vec3::new(0.0, 0.335, -0.474)) * rx(0.324) * Mat4::from_rotation_y(-b.steer); add(&p[0], root); add(&p[1], fork); add(&p[2], fork * t(Vec3::new(0.0, -0.0242, -0.072)) * rx(roll)); add(&p[3], root * t(Vec3::new(0.0, 0.335, 0.55)) * rx(roll)); add(&p[4], root * t(Vec3::new(0.0, 0.3, 0.12)) * rx(-b.crank)); if let Some(a) = p.get(5) { add(a, root); } if let Some(a) = p.get(6) { add(a, fork * rx(-0.324) * t(Vec3::new(0.0, -0.335, 0.474))); } }
        gpu.set_hero(&v, &i, at);
    }

    // ---------- what is written over the picture
    fn write(&self, out: &mut Vec<HudV>, size: [u32; 2], stats: [u32; 2]) {
        let (w, h) = (size[0] as f32, size[1] as f32); let u = (h / 900.0).clamp(0.7, 2.5); let mut p = Pen { l: &self.letters, w, h, out }; if let Some(m) = self.map { return self.draw_map(&mut p, m, [0.0, 0.0, w, h], u, true); } if self.bare { return; } let b = &self.bike; let e = 26.0 * u;
        let v = format!("{:.0}", b.v.abs() * 3.6); let a = p.l.wide(&v, 64.0 * u); p.title(w - e - a - 52.0 * u, h - e - 6.0 * u, 64.0 * u, &v, 1.0); p.title(w - e - 44.0 * u, h - e - 6.0 * u, 18.0 * u, "km/h", 0.85);
        let (n, q) = &self.place; let x = e + 236.0 * u; if !n.is_empty() { p.title(x, h - e - 30.0 * u, 26.0 * u, n, 1.0); } p.title(x, h - e - 6.0 * u, 17.0 * u, q, 0.85); self.draw_map(&mut p, [b.x, b.z, 0.62 * u], [e, h - e - 210.0 * u, 210.0 * u, 210.0 * u], u, false);
        let t = format!("{:.0} fps", self.fps); let a = p.l.wide(&t, 16.0 * u); p.title(w - e - a, e + 12.0 * u, 16.0 * u, &t, 0.8); let t = format!("{} / {}", self.seen.len(), self.marks.len()); let a = p.l.wide(&t, 16.0 * u); p.title(w - e - a, e + 34.0 * u, 16.0 * u, &t, 0.8); if self.keys.contains(&KeyCode::F3) { let t = format!("cpu {:.1} ms, worst {:.0} ms, {} draws, {:.1} M triangles, {} of {} things, {} for rays", self.work, self.slow, stats[0], stats[1] as f32 / 1e6, self.stat[0], self.stat[1], self.met.len()); let a = p.l.wide(&t, 16.0 * u); p.title(w - e - a, e + 56.0 * u, 16.0 * u, &t, 0.8); }
        if let Some((a, b, t)) = &self.note { let f = t.min(1.0); let l = p.l.wide(a, 34.0 * u); p.title((w - l) / 2.0, h * 0.14, 34.0 * u, a, f); let mut y = h * 0.14 + 30.0 * u; let mut line = String::new(); for q in b.split(' ').chain([""]) { let t = if line.is_empty() { q.to_string() } else { format!("{line} {q}") }; if q.is_empty() || p.l.wide(&t, 18.0 * u) > 620.0 * u { let l = p.l.wide(&line, 18.0 * u); p.title((w - l) / 2.0, y, 18.0 * u, &line, f * 0.95); y += 25.0 * u; line = q.to_string(); } else { line = t; } } }
        if self.help { let l = [("W A S D / arrows", "ride and steer"), ("Shift", "sprint"), ("Space", "hop"), ("C", "skid"), ("Q / drag", "look round"), ("V", "own eyes / from behind"), ("T", "time of day"), ("L", "traced light: off, low, high"), ("M", "map: click to go there"), ("N / B", "next / previous start"), ("R", "back to the street"), ("H", "hide all this"), ("F3 / F11", "numbers / full screen"), ("F1", "this help")]; let (x, y, s) = (e, e, 24.0 * u); p.rect(x, y, 380.0 * u, (l.len() as f32 + 1.0) * s, [0.08, 0.10, 0.12, 0.62]); for (i, (a, b)) in l.iter().enumerate() { let y = y + (i as f32 + 1.2) * s; p.text(x + 16.0 * u, y, 16.0 * u, a, [1.0, 0.86, 0.55, 1.0]); p.text(x + 176.0 * u, y, 16.0 * u, b, [1.0, 1.0, 1.0, 0.95]); } }
    }
    /// The streets from above, north up. m: middle and dots a metre. r: where on the screen.
    fn draw_map(&self, p: &mut Pen, m: [f32; 3], r: [f32; 4], u: f32, whole: bool) {
        let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0); let to = |x: f32, z: f32| [cx + (x - m[0]) * m[2], cy + (z - m[1]) * m[2]]; p.rect(r[0], r[1], r[2], r[3], [0.10, 0.12, 0.14, if whole { 0.93 } else { 0.6 }]); let n = &self.streets.net; let max = if m[2] < 0.07 { 2 } else if m[2] < 0.12 { 3 } else if m[2] < 0.3 { 5 } else { 7 }; let reach = r[2].max(r[3]) / 2.0 / m[2]; let cut = |a: [f32; 2]| a[0] >= r[0] && a[0] <= r[0] + r[2] && a[1] >= r[1] && a[1] <= r[1] + r[3];
        for s in &n.segs { let k = n.rank[s.e as usize]; if k > max || (s.a[0] - m[0]).abs() > reach + s.l || (s.a[1] - m[1]).abs() > reach + s.l { continue; } let (mut a, mut b) = (to(s.a[0], s.a[1]), to(s.b[0], s.b[1])); if !cut(a) && !cut(b) { continue; } if !whole { for _ in 0..8 { let c = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; if !cut(a) { a = c; } else if !cut(b) { b = c; } else { break; } } if !cut(a) || !cut(b) { continue; } } p.line(a, b, (n.w[s.e as usize] * m[2]).max(if k < 4 { 1.6 } else { 0.9 }), if k < 4 { [0.86, 0.80, 0.66, 0.95] } else { [0.62, 0.65, 0.68, 0.9] }); }
        for (i, q) in self.marks.iter().enumerate() { let a = to(q.at[0], q.at[2]); if cut(a) { p.disc(a[0], a[1], 4.0 * u, if self.seen.contains(&i) { [0.45, 0.85, 0.5, 1.0] } else { [1.0, 0.70, 0.25, 1.0] }); if whole && m[2] > 0.28 { p.title(a[0] + 7.0 * u, a[1] + 5.0 * u, 13.0 * u, &q.name, 0.9); } } }
        let b = &self.bike; let a = to(b.x, b.z); let (s, c) = (b.yaw.sin(), -b.yaw.cos()); let k = 9.0 * u; p.quad([[a[0] + s * k, a[1] + c * k], [a[0] - s * k * 0.7 - c * k * 0.6, a[1] - c * k * 0.7 + s * k * 0.6], [a[0] - s * k * 0.3, a[1] - c * k * 0.3], [a[0] - s * k * 0.7 + c * k * 0.6, a[1] - c * k * 0.7 - s * k * 0.6]], [0.95, 0.25, 0.2, 1.0]);
        if whole { p.title(24.0 * u, 40.0 * u, 24.0 * u, "Click on a street to go there. Drag to move, wheel to zoom, M to close.", 0.95); }
    }

    // ---------- without a window
    pub fn shot(&mut self, path: &str, after: f32, fly: Option<[f32; 5]>) -> Result<(), String> { self.help = false; let c = self.gpu.as_ref().unwrap().canvas(); let v = c.create_view(&Default::default()); for i in 0..40 + (after * 60.0) as i32 { if after > 0.0 { self.steer_itself(); } self.tick(1.0 / 60.0); if i % 20 == 0 && after > 0.0 { self.wait_for_city(); } if i > (after * 60.0) as i32 - 40 { self.draw(&v); } } if let Some(f) = fly { self.cam = Camera { pos: Vec3::new(f[0], f[1] + self.land.height(f[0], f[2]), f[2]), yaw: f[3].to_radians(), pitch: f[4].to_radians(), roll: 0.0, fov: 60.0 }; } self.note = None; for _ in 0..if fly.is_some() { 60 } else { 1 } { self.draw(&v); } let g = self.gpu.as_ref().unwrap(); g.save(&c, path)?; println!("{path}: {} draws, {:.2} M triangles, {} of {} things", g.stats[0], g.stats[1] as f32 / 1e6, self.stat[0], self.stat[1]); Ok(()) }
    /// Rides along the streets and measures the time from the start of a frame until the graphics card has finished it.
    pub fn bench(&mut self, secs: f32) -> Result<(), String> {
        self.help = false; let c = self.gpu.as_ref().unwrap().canvas(); let v = c.create_view(&Default::default()); let mut times: Vec<f32> = Vec::new(); let mut work = 0.0; let (mut tri, mut far) = (0u64, 0.0); let t0 = std::time::Instant::now(); let from = [self.bike.x, self.bike.z]; 
        for _ in 0..5 { self.tick(1.0 / 60.0); self.draw(&v); self.gpu.as_ref().unwrap().device.poll(wgpu::Maintain::Wait); } let cells0 = self.built;
        while t0.elapsed().as_secs_f32() < secs { let t = std::time::Instant::now(); self.steer_itself(); let last = times.last().map_or(1.0 / 60.0, |t| t / 1000.0); self.tick(last); self.draw(&v); let g = self.gpu.as_ref().unwrap(); g.device.poll(wgpu::Maintain::Wait); times.push(t.elapsed().as_secs_f32() * 1000.0); work += self.work; tri += g.stats[1] as u64; far += self.bike.v * last; }
        let n = times.len() as f32; let sum: f32 = times.iter().sum(); let mut s = times.clone(); s.sort_by(f32::total_cmp); let q = |p: f32| s[((s.len() - 1) as f32 * p) as usize]; println!("{} frames in {:.1} s: {:.0} a second. Middle {:.2} ms, 99 of 100 under {:.2} ms, worst {:.1} ms. Processor {:.2} ms a frame, {:.2} M triangles.", times.len(), sum / 1000.0, n / sum * 1000.0, q(0.5), q(0.99), q(1.0), work / n, tri as f32 / n / 1e6); println!("{} frames took more than 16.7 ms, {} more than 8 ms; {} cells came in on the way.", times.iter().filter(|t| **t > 16.7).count(), times.iter().filter(|t| **t > 8.0).count(), self.built - cells0); println!("Rode {far:.0} m from ({:.0}, {:.0}) to ({:.0}, {:.0}).", from[0], from[1], self.bike.x, self.bike.z); Ok(())
    }
    /// Holds the bike in its lane, for the checks.
    pub fn steer_itself(&mut self) { use KeyCode::*; self.keys.clear(); self.keys.extend([KeyW, ShiftLeft]); let b = &self.bike; let (fx, fz) = b.fwd(); if let Some(q) = self.streets.net.nearest(b.x + fx * 9.0, b.z + fz * 9.0, 40.0, 6) { let w = if q.at.dx * fx + q.at.dz * fz > 0.0 { 1.0 } else { -1.0 }; let k = if self.streets.net.one[q.e as usize] { 0.0 } else { self.streets.net.w[q.e as usize] / 5.0 }; let (tx, tz) = (q.at.x - q.at.dz * w * k + q.at.dx * w * 5.0, q.at.z + q.at.dx * w * k + q.at.dz * w * 5.0); let e = bike::angle_to(b.yaw, (tx - b.x).atan2(-(tz - b.z))); if e > 0.04 { self.keys.insert(KeyD); } else if e < -0.04 { self.keys.insert(KeyA); } if e.abs() > 0.5 && b.v > 4.0 { self.keys.remove(&KeyW); self.keys.insert(KeyS); } } if self.bike.v < 0.3 && self.time as i32 % 9 == 8 { let (x, z, y) = (self.bike.x + 25.0 * fx, self.bike.z + 25.0 * fz, self.bike.yaw); let c = std::mem::take(&mut self.life.cars); self.go_to(x, z, y); self.life.cars = c; } }
    pub fn simulate(&mut self, secs: f32) -> Result<(), String> { self.wait_for_city(); let a = [self.bike.x, self.bike.z]; let n = (secs * 60.0) as usize; let mut hits = 0; for i in 0..n { self.steer_itself(); self.tick(1.0 / 60.0); if self.bike.hit > 0.0 { hits += 1; self.bike.hit = 0.0; } if i % 120 == 0 { let b = &self.bike; println!("t {:5.1}  x {:8.1}  z {:8.1}  {:4.1} km/h  crank {:6.1}  underfoot {}  land {:.1}  {} cars moving, {} people  {}", i as f32 / 60.0, b.x, b.z, b.v * 3.6, b.crank, self.streets.surface(b.x, b.z), self.land.height(b.x, b.z), self.life.cars.iter().filter(|c| c.v > 0.3).count(), self.life.peds.len(), self.place.0); } } let b = &self.bike; println!("Rode {:.0} m, now {:.0} m from the start; touched something in {hits} of {n} steps.", b.dist, (b.x - a[0]).hypot(b.z - a[1])); if b.dist < 1.0 { return Err("the bike did not move".into()); } Ok(()) }
}
fn crowd_push(c: &mut Crowd, v: &View, m: usize, i: Inst, p: Vec3) { if v.ball(p + Vec3::Y * 2.8, 1.0) { c.seen[0][m].push(i); } }
