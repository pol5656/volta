// Bodies with bones: people close by are bent on the processor, so that they walk without steps between pictures, look round, jump, wave, fall over and get up again.
// Falls are points held together by rods (Verlet), which also carry the chairs, bins and lamps that get knocked over.
use crate::bike::damp;
use crate::models::{nm, V};
use crate::world::{Land, Streets};
use glam::{Mat3, Quat, Vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

// ---------- the bones
pub const B: usize = 26;
const PELVIS: usize = 0; const CHEST: usize = 3; const NECK: usize = 4; const HEAD: usize = 5; const ARM_L: usize = 7; const FORE_L: usize = 8; const ARM_R: usize = 11; const FORE_R: usize = 12; const THIGH_L: usize = 14; const SHIN_L: usize = 15; const FOOT_L: usize = 16; const THIGH_R: usize = 18; const SHIN_R: usize = 19; const FOOT_R: usize = 20;
/// Where the hips are, and how each bone is turned against the one it hangs from.
#[derive(Clone, Copy)] pub struct Pose { pub hip: Vec3, pub q: [Quat; B] }
/// Every joint in the world.
#[derive(Clone, Copy)] pub struct Joints { pub p: [Vec3; B], pub q: [Quat; B] }
type Clips = HashMap<String, Vec<Pose>>;
pub struct Rig { pub name: String, pub speed: f32, looks: Vec<u8>, parts: [[usize; 4]; 3], rest: [Vec3; B], pub h: f32, clips: Arc<Clips> }
pub struct Rigs { /** what they wear: one of the four of wardrobe.rs */ pub wear: usize, v: [Vec<V>; 4], i: Vec<u32>, w: Vec<[u8; 8]>, pub rigs: Vec<Rig>, parents: [usize; B], pub sheets: usize }

impl Pose {
    pub fn mix(&self, o: &Pose, k: f32) -> Pose { if k <= 0.0 { return *self; } if k >= 1.0 { return *o; } Pose { hip: self.hip.lerp(o.hip, k), q: std::array::from_fn(|i| self.q[i].lerp(o.q[i], k)) } }
    /// Turns one bone further, about the axes of the body: x bends (a leg goes forward), y turns, z leans to the side.
    pub fn bend(&mut self, b: usize, x: f32, y: f32, z: f32) { self.q[b] = Quat::from_euler(glam::EulerRot::YXZ, y, x, z) * self.q[b]; }
    /// Down on bent knees: 0 stands, 1 squats.
    pub fn squat(&mut self, k: f32, leg: f32) { let a = k * 1.25; self.hip.y -= leg * (1.0 - a.cos()) * 0.98; for (t, s, f) in [(THIGH_L, SHIN_L, FOOT_L), (THIGH_R, SHIN_R, FOOT_R)] { self.bend(t, a, 0.0, 0.0); self.bend(s, -2.0 * a, 0.0, 0.0); self.bend(f, a, 0.0, 0.0); } self.bend(1, -0.5 * k, 0.0, 0.0); self.bend(HEAD, 0.35 * k, 0.0, 0.0); self.hip.z += 0.12 * k; }
}
/// What somebody is doing, for pose().
#[derive(Clone, Copy, Default)] pub struct Doing { pub v: f32, pub go: f32, pub run: f32, pub phase: f32, pub t: f32, pub gest: Option<(&'static str, f32)>, pub look: f32, pub nod: f32, pub squat: f32, pub air: f32, pub rise: f32, pub lean: f32, /** whoever passes: at which side, and how close */ pub pass: [f32; 2], /** turns towards them (1) or away (-1) */ pub way: f32, pub pitch: f32, pub reel: [f32; 2], pub pant: f32 }

impl Rigs {
    pub fn load(assets: &str) -> Result<Rigs, String> {
        let path = format!("{assets}/rigs.bin"); let b = std::fs::read(&path).map_err(|e| format!("{path}: {e}. Run: node volta-rs/bake/bake.mjs rigs"))?; let hl = u32::from_le_bytes(b[0..4].try_into().unwrap()) as usize; let head: serde_json::Value = serde_json::from_slice(&b[4..4 + hl]).map_err(|e| e.to_string())?; let n = |k: &str| head[k].as_u64().unwrap_or(0) as usize; let at = 4 + hl;
        let v: Vec<V> = bytemuck::pod_collect_to_vec(&b[at..at + n("vertices") * 24]); let i: Vec<u32> = bytemuck::pod_collect_to_vec(&b[at + n("vertices") * 24..at + n("vertices") * 24 + n("indices") * 4]); let w = std::fs::read(format!("{assets}/rigs-weights.bin")).map_err(|e| format!("rigs-weights.bin: {e}"))?; let w: Vec<[u8; 8]> = w.chunks_exact(8).map(|c| c.try_into().unwrap()).collect(); if w.len() != v.len() { return Err("rigs.bin and rigs-weights.bin do not belong together".into()); }
        let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32; let p3 = |v: &serde_json::Value| Vec3::new(f(&v[0]), f(&v[1]), f(&v[2])); let mut rigs = Vec::new(); let mut last: Arc<Clips> = Arc::default();
        for r in head["rigs"].as_array().into_iter().flatten() { if let Some(c) = r["clips"].as_object() { last = Arc::new(c.iter().map(|(k, l)| (k.clone(), l.as_array().into_iter().flatten().map(|q| Pose { hip: p3(q), q: std::array::from_fn(|j| Quat::from_xyzw(f(&q[3 + j * 4]), f(&q[4 + j * 4]), f(&q[5 + j * 4]), f(&q[6 + j * 4])).normalize()) }).collect())).collect()); }
            rigs.push(Rig { name: r["name"].as_str().unwrap_or("").into(), speed: f(&r["speed"]), looks: r["looks"].as_array().into_iter().flatten().map(|v| v.as_u64().unwrap_or(0) as u8).collect(), parts: std::array::from_fn(|k| std::array::from_fn(|j| r["parts"][k][j].as_u64().unwrap_or(0) as usize)), rest: std::array::from_fn(|j| p3(&r["J"][j])), h: f(&r["H"]), clips: last.clone() }); }
        if head["sheets"].is_null() || rigs.iter().any(|r: &Rig| r.looks.len() != crate::dress::LOOKS * 33) { return Err(format!("{path} is from an older game. Run: node volta-rs/bake/bake.mjs rigs")); } let parents = std::array::from_fn(|k| head["parents"][k].as_i64().unwrap_or(0).max(0) as usize); let sheets = n("sheets"); let file = std::fs::File::open(format!("{assets}/people.rgba")).map_err(|e| format!("people.rgba: {e}"))?; let side = (file.metadata().map_err(|e| e.to_string())?.len() as f64 / 4.0 / sheets.max(1) as f64).sqrt() as u64;
        let mut texel = |q: &V| -> [u8; 4] { use std::io::{Read, Seek, SeekFrom}; let mut c = [0; 4]; let at = |v: u32| (v as f64 / 65535.0 * (side - 1) as f64) as u64; let _ = (&file).seek(SeekFrom::Start((((q.col >> 8 & 0xff) as u64 * side + at(q.uv >> 16)) * side + at(q.uv & 0xffff)) * 4)).and_then(|_| (&file).read_exact(&mut c)); c };
        let mut all = crate::wardrobe::Closet::default(); for r in &mut rigs { let c = crate::wardrobe::sew(&crate::wardrobe::Body { name: &r.name, rest: &r.rest, parts: r.parts }, &v, &i, &w, &mut texel); let (vo, io) = (all.w.len(), all.i.len()); r.parts = c.parts.map(|p| [p[0] + vo, p[1], p[2] + io, p[3]]); all.w.extend(c.w); all.i.extend(c.i); for (a, b) in all.v.iter_mut().zip(c.v) { a.extend(b); } }
        Ok(Rigs { wear: crate::wardrobe::MILD, v: all.v, i: all.i, w: all.w, rigs, parents, sheets })
    }
    /// Every look of everybody, a row each: the baked colours and those of the wardrobe, four bytes each.
    pub fn looks(&self) -> Vec<u8> { let mut o = Vec::new(); for (who, r) in self.rigs.iter().enumerate() { for (k, l) in r.looks.chunks_exact(33).enumerate() { for c in l.chunks_exact(3) { o.extend([c[0], c[1], c[2], 255]); } crate::wardrobe::colours(who, k, &mut o); } } o }
    fn clip(&self, who: usize, name: &str, t: f32) -> Pose { let c = &self.rigs[who].clips; let l = c.get(name).or_else(|| c.get("idle")).unwrap(); let n = l.len(); let t = t.rem_euclid(1.0) * n as f32; let k = t as usize % n; l[k].mix(&l[(k + 1) % n], t.fract()) }
    pub fn rest(&self, who: usize) -> &[Vec3; B] { &self.rigs[who].rest }
    pub fn leg(&self, who: usize) -> f32 { let r = &self.rigs[who].rest; r[THIGH_L].y - r[FOOT_L].y }
    /// Metres that one turn of the walk covers.
    pub fn stride(&self, who: usize, v: f32) -> f32 { let v = v.abs(); crate::gait::stride(v, self.rigs[who].speed, self.rigs[who].h) }
    pub fn pose(&self, who: usize, d: &Doing) -> Pose {
        let mut p = self.clip(who, "idle", d.t * 0.045); if d.go > 0.01 { let mut w = self.clip(who, "walk", d.phase); if d.run > 0.01 { w = w.mix(&self.clip(who, "run", d.phase), d.run); } p = p.mix(&w, d.go); }
        if let Some((g, k)) = d.gest { let (name, sp) = match g { "talk" => ("talk", 0.28), "dance" => ("talk", 0.5), g => (g, 0.05) }; let seated = g.starts_with("sit"); let mut q = self.clip(who, if seated { "sit" } else { name }, d.t * sp); if seated && g.len() > 3 { let up = self.clip(who, &g[3..], d.t * if g == "sittalk" { 0.28 } else { 0.05 }); for b in 1..B { if !(14..22).contains(&b) { q.q[b] = up.q[b]; } } if g == "sitphone" { q.bend(NECK, -0.25, 0.0, 0.0); } } if !seated && d.go > 0.05 { let legs = p; for b in [0, THIGH_L, SHIN_L, FOOT_L, 17, THIGH_R, SHIN_R, FOOT_R, 21] { q.q[b] = legs.q[b]; } q.hip = legs.hip; } p = p.mix(&q, k);
            match g { "pat" => { p.squat(k * 0.62, self.leg(who)); p.bend(1, -0.42 * k, 0.0, 0.0); p.bend(HEAD, 0.2 * k, 0.0, 0.0); } "wave" => { p.bend(FORE_R, 0.0, 0.0, (d.t * 9.0).sin() * 0.45 * k); } "dance" => { let b = d.t * TAU * 1.05; p.squat(k * (0.10 + 0.10 * (b * 2.0).sin()), self.leg(who)); p.bend(1, 0.0, b.sin() * 0.35 * k, (b + 0.6).sin() * 0.12 * k); p.bend(ARM_L, 0.9 * k + 0.5 * b.sin() * k, 0.0, -0.5 * k); p.bend(ARM_R, 0.9 * k - 0.5 * b.sin() * k, 0.0, 0.5 * k); p.bend(FORE_L, 0.9 * k, 0.0, 0.0); p.bend(FORE_R, 0.9 * k, 0.0, 0.0); p.bend(HEAD, 0.12 * (b * 2.0).sin() * k, 0.0, 0.0); } "clap" => { for (a, f, s) in [(ARM_L, FORE_L, 1.0f32), (ARM_R, FORE_R, -1.0)] { p.bend(a, 0.75 * k, 0.0, 0.0); p.bend(f, 1.0 * k, -s * (0.55 + 0.25 * (d.t * 16.0).sin()) * k, 0.0); } } "rap" | "beatbox" => { let b = d.t * TAU * 1.5; p.squat(k * (0.10 + 0.07 * b.sin()), self.leg(who)); p.bend(1, -0.08 * k, 0.16 * (b * 0.25).sin() * k, 0.0); p.bend(HEAD, 0.10 * b.sin() * k, 0.0, 0.0); } "guitar" | "drum" => { let b = d.t * TAU; p.squat(k * (0.05 + 0.04 * b.sin()), self.leg(who)); p.bend(HEAD, (-0.14 + 0.09 * b.sin()) * k, 0.0, 0.0); } "fiddle" => { p.bend(1, 0.0, 0.10 * (d.t * 0.9).sin() * k, 0.06 * (d.t * 1.3).sin() * k); p.bend(HEAD, -0.12 * k, 0.22 * k, 0.20 * k); } "skate" => { p.squat(k * 0.30, self.leg(who)); p.bend(HEAD, 0.0, 0.9 * (d.t * 0.4).sin() * k, 0.0); } "stretch" => { if (d.t * 0.11).fract() < 0.5 { p.bend(1, 0.0, 0.0, 0.30 * k); } else { p.bend(1, -0.95 * k, 0.0, 0.0); p.bend(HEAD, -0.3 * k, 0.0, 0.0); } } "bowl" => { p.squat(k * 0.16, self.leg(who)); p.bend(1, -0.22 * k, 0.0, 0.0); } "read" => { p.bend(NECK, -0.20 * k, 0.0, 0.0); p.bend(HEAD, -0.22 * k, 0.0, 0.0); } "kick" => { p.bend(THIGH_R, 0.75 * k, 0.0, 0.0); p.bend(SHIN_R, -0.45 * k, 0.0, 0.0); } "shove" => { let e = (k * PI).sin(); p.bend(1, -0.35 * e, 0.0, 0.0); for a in [ARM_L, ARM_R] { p.bend(a, 1.35 * e, 0.0, 0.0); } } _ => {} } }
        if let Some((g, k)) = d.gest { crate::gait::habit(&mut p, g, k, d.t); } crate::gait::weight(&mut p, d.pitch, d.reel, d.pant, d.t); if d.pass[1] > 0.01 { crate::gait::give_way(&mut p, d.pass[0], d.pass[1], if d.way < 0.0 { -1.0 } else { 1.0 }); }
        if d.lean.abs() > 0.004 { p.q[0] = Quat::from_rotation_z(d.lean) * p.q[0]; } if d.squat > 0.003 { p.squat(d.squat, self.leg(who)); }
        if d.air > 0.003 { let (a, up) = (d.air, d.rise.clamp(-1.0, 1.0)); let k = 0.6 + 0.4 * up; p.bend(THIGH_L, 0.95 * a * k, 0.0, 0.0); p.bend(SHIN_L, -1.35 * a * k, 0.0, 0.0); p.bend(THIGH_R, 0.25 * a, 0.0, 0.0); p.bend(SHIN_R, -0.8 * a * k, 0.0, 0.0); p.bend(FOOT_L, -0.35 * a, 0.0, 0.0); p.bend(FOOT_R, -0.45 * a, 0.0, 0.0); let s = 0.75 + 0.35 * -up; p.bend(ARM_L, 0.35 * a, 0.0, -s * a); p.bend(ARM_R, 0.35 * a, 0.0, s * a); p.bend(FORE_L, 0.6 * a, 0.0, 0.0); p.bend(FORE_R, 0.6 * a, 0.0, 0.0); p.bend(1, -0.12 * a, 0.0, 0.0); }
        if d.look != 0.0 || d.nod != 0.0 { let l = d.look.clamp(-1.25, 1.25); p.bend(CHEST, 0.0, -l * 0.18, 0.0); p.bend(NECK, d.nod * 0.4, -l * 0.32, 0.0); p.bend(HEAD, d.nod * 0.6, -l * 0.5, 0.0); } p
    }
    /// Where every joint is: somebody whose feet are at `at`, facing `yaw`.
    pub fn joints(&self, who: usize, p: &Pose, at: Vec3, yaw: f32) -> Joints { let r = Quat::from_rotation_y(-yaw); let rest = &self.rigs[who].rest; let mut j = Joints { p: [Vec3::ZERO; B], q: [Quat::IDENTITY; B] }; j.p[0] = at + r * p.hip; j.q[0] = r * p.q[0].normalize(); for b in 1..B { let a = self.parents[b]; j.q[b] = j.q[a] * p.q[b].normalize(); j.p[b] = j.p[a] + j.q[a] * (rest[b] - rest[a]); } j }
    /// One hand goes to a point: s -1 the left, 1 the right; k: how far.
    pub fn reach(&self, who: usize, j: &mut Joints, s: f32, to: Vec3, k: f32, yaw: f32) {
        let r = &self.rigs[who].rest; let (a, b, c, f) = if s < 0.0 { (ARM_L, ARM_L + 1, ARM_L + 2, 22) } else { (ARM_R, ARM_R + 1, ARM_R + 2, 24) }; let turn = Quat::from_rotation_y(-yaw); let to = j.p[c].lerp(to, k.clamp(0.0, 1.0)); let (e, h) = bend(j.p[a], to, r[a].distance(r[b]), r[b].distance(r[c]), turn * Vec3::new(s * 0.7, -1.0, 0.35));
        j.q[a] = arc(j.q[self.parents[a]], e - j.p[a], r[b] - r[a]); j.p[b] = e; j.q[b] = arc(j.q[a], h - e, r[c] - r[b]); j.p[c] = h; j.q[c] = j.q[b]; let curl = Quat::from_axis_angle(j.q[c] * Vec3::X, -1.1 * k); for f in [f, f + 1] { let q = self.parents[f]; j.p[f] = j.p[q] + j.q[q] * (r[f] - r[q]); j.q[f] = curl * j.q[c]; }
    }
    /// Somebody on a bike or a scooter that stands at the origin and looks along -z. foot: the left one is on the ground.
    pub fn ride(&self, who: usize, s: &crate::riders::Perch, crank: f32, foot: bool) -> Joints {
        let r = &self.rigs[who].rest; let mut j = self.joints(who, &self.clip(who, "idle", 0.0), Vec3::ZERO, 0.0); let own = j; let tilt = |a: f32| Quat::from_rotation_x(-a); j.p[0] = s.hip; j.q[0] = tilt(s.lean * 0.4); for (b, k) in [(1, 0.8), (2, 1.15), (3, 1.3), (4, 0.7), (5, 0.12), (6, 1.3), (10, 1.3)] { j.q[b] = tilt(s.lean * k); }
        let set = |j: &mut Joints, b: usize| { let a = self.parents[b]; j.p[b] = j.p[a] + j.q[a] * (r[b] - r[a]); }; for b in 1..7 { set(&mut j, b); } set(&mut j, 10); set(&mut j, ARM_L); set(&mut j, ARM_R); set(&mut j, THIGH_L); set(&mut j, THIGH_R);
        for (side, arm, thigh) in [(-1.0f32, ARM_L, THIGH_L), (1.0, ARM_R, THIGH_R)] {
            let (a, b, c) = (arm, arm + 1, arm + 2); let grip = Vec3::new(s.grip.x * side, s.grip.y, s.grip.z) + Vec3::new(0.0, 0.015, 0.055); let (l1, l2) = (r[a].distance(r[b]), r[b].distance(r[c])); let (e, h) = bend(j.p[a], grip, l1, l2, Vec3::new(side * 0.8, -1.0, 0.25)); j.q[a] = arc(j.q[3], e - j.p[a], r[b] - r[a]); j.p[b] = e; j.q[b] = arc(j.q[a], h - e, r[c] - r[b]); j.p[c] = h; j.q[c] = arc(j.q[b], Vec3::new(-side * 0.05, -0.10, -1.0), r[if side < 0.0 { 22 } else { 24 }] - r[c]);
            for f in if side < 0.0 { [22, 23] } else { [24, 25] } { let k = self.parents[f]; j.p[f] = j.p[k] + j.q[k] * (r[f] - r[k]); j.q[f] = Quat::from_rotation_x(-1.25) * j.q[c]; }
            let (a, b, c) = (thigh, thigh + 1, thigh + 2); let g = if side < 0.0 { crank } else { crank + PI }; let pedal = if foot && side < 0.0 { Vec3::new(-0.30, 0.0, s.crank.z + 0.16) } else { Vec3::new(s.crank.x * side, s.crank.y + s.arm * g.sin(), s.crank.z + s.arm * g.cos()) }; let sole = r[c].y + if foot && side < 0.0 { 0.0 } else { 0.012 }; let (l1, l2) = (r[a].distance(r[b]), r[b].distance(r[c])); let (e, h) = bend(j.p[a], pedal + Vec3::new(0.0, sole, 0.10), l1, l2, Vec3::new(side * 0.12, 0.1, -1.0)); j.q[a] = arc(j.q[0], e - j.p[a], r[b] - r[a]); j.p[b] = e; j.q[b] = arc(j.q[a], h - e, r[c] - r[b]); j.p[c] = h; j.q[c] = Quat::from_rotation_x(if s.arm > 0.0 { -0.10 - 0.16 * g.cos() } else { 0.0 }); j.q[c + 1] = j.q[c]; j.p[c + 1] = h + j.q[c] * (r[c + 1] - r[c]);
        }
        let _ = own; j
    }
    fn local(&self, j: &Joints, at: Vec3, yaw: f32) -> Pose { let r = Quat::from_rotation_y(yaw); Pose { hip: r * (j.p[0] - at), q: std::array::from_fn(|b| if b == 0 { r * j.q[0] } else { j.q[self.parents[b]].inverse() * j.q[b] }) } }
    /// Bends the skin over the bones and adds it to a mesh whose corners are measured from `from`. grain: 0 with fingers and folds, for whoever is very close, to 2 for far away. look: how they are dressed; without it the instance says so.
    pub fn skin(&self, who: usize, look: Option<u16>, j: &Joints, from: Vec3, grain: usize, v: &mut Vec<V>, i: &mut Vec<u32>) {
        let r = &self.rigs[who]; let m: [(Mat3, Vec3); B] = std::array::from_fn(|b| { let q = Mat3::from_quat(j.q[b]); (q, j.p[b] - from - q * r.rest[b]) }); let [vo, n, io, c] = r.parts[grain]; let dress = look.map_or(0, |l| (crate::dress::tint(who, l) & 0xffff) << 16); let o = v.len() as u32;
        v.extend(self.v[self.wear][vo..vo + n].iter().zip(&self.w[vo..vo + n]).map(|(q, w)| { let p = Vec3::from(q.pos); let d = Vec3::new((q.nm as u8 as i8) as f32, ((q.nm >> 8) as u8 as i8) as f32, ((q.nm >> 16) as u8 as i8) as f32); let (mut a, mut e, mut s) = (Vec3::ZERO, Vec3::ZERO, 0.0f32); for k in 0..4 { if w[4 + k] == 0 { continue; } let g = w[4 + k] as f32; let (q, t) = &m[w[k] as usize]; a += (*q * p + *t) * g; e += *q * d * g; s += g; } V { pos: (a / s.max(1.0)).to_array(), nm: nm(e.normalize_or_zero().to_array(), q.nm >> 24), col: q.col | dress, uv: q.uv } })); i.extend(self.i[io..io + c].iter().map(|k| k + o));
    }
}

// ---------- points and rods
/// A car as something to hit: its middle, heading, half its length and width, its height, and how high the road lies.
#[derive(Clone, Copy)] pub struct Block { pub x: f32, pub z: f32, pub yaw: f32, pub long: f32, pub wide: f32, pub tall: f32, pub y: f32, /** parked: its walls belong to the street as well, and only this box knows how low they are */ pub stands: bool }
impl Block { /// How high the car is at a spot along it: bonnet, windscreen, roof, boot.
    fn top(&self, a: f32) -> f32 { let k = a / self.long; if self.tall > 2.0 { return self.tall; } let hood = self.tall * 0.62; if k > 0.45 { hood - (k - 0.45) * 0.3 } else if k > 0.05 { hood + (0.45 - k) / 0.4 * (self.tall - hood) } else if k > -0.55 { self.tall } else { self.tall - (-0.55 - k) / 0.45 * (self.tall - hood) * 0.9 } } }
pub struct Site<'a> { pub land: &'a Land, pub st: &'a Streets, pub cars: &'a [Block] }
impl Site<'_> { pub fn floor(&self, x: f32, z: f32) -> f32 { self.land.floor(x, z) + self.st.step(x, z) } }
const H: f32 = 1.0 / 120.0;
#[derive(Clone)] pub struct Points { pub p: Vec<Vec3>, q: Vec<Vec3>, r: Vec<f32>, rods: Vec<(usize, usize, f32, f32)>, apart: Vec<(usize, usize, f32)>, left: f32, grip: f32, pub hard: f32 }
impl Points {
    fn new(p: Vec<Vec3>, r: Vec<f32>, grip: f32) -> Points { Points { q: p.clone(), p, r, rods: Vec::new(), apart: Vec::new(), left: 0.0, grip, hard: 0.0 } }
    fn rod(&mut self, a: usize, b: usize, k: f32) { let l = self.p[a].distance(self.p[b]); self.rods.push((a, b, l, k)); }
    pub fn push(&mut self, k: usize, v: Vec3) { self.q[k] -= v * H; }
    pub fn speed(&self) -> f32 { self.p.iter().zip(&self.q).map(|(a, b)| a.distance(*b)).sum::<f32>() / self.p.len() as f32 / H }
    pub fn mid(&self) -> Vec3 { self.p.iter().sum::<Vec3>() / self.p.len() as f32 }
    /// Moves on by dt. more: whatever else holds the points in shape.
    fn step(&mut self, dt: f32, s: &Site, soft: f32, more: impl Fn(&mut [Vec3])) {
        self.left += dt.min(0.05); while self.left >= H { self.left -= H; let n = self.p.len(); let mean = (0..n).map(|k| self.p[k] - self.q[k]).sum::<Vec3>() / n as f32;
            for k in 0..n { let mut v = self.p[k] - self.q[k]; v = mean + (v - mean) * 0.992; let l = v.length(); if l > 34.0 * H { v *= 34.0 * H / l; } self.q[k] = self.p[k]; self.p[k] += v * 0.9992 - Vec3::Y * 9.81 * H * H; }
            for _ in 0..7 { for &(a, b, l, k) in &self.rods { let d = self.p[b] - self.p[a]; let e = d.length().max(1e-4); let k = if k < 0.0 { soft * -k } else { k }; let c = d * ((e - l) / e * 0.5 * k); self.p[a] += c; self.p[b] -= c; } for &(a, b, l) in &self.apart { let d = self.p[b] - self.p[a]; let e = d.length().max(1e-4); if e < l { let c = d * ((e - l) / e * 0.35); self.p[a] += c; self.p[b] -= c; } } more(&mut self.p); }
            for k in 0..n { let r = self.r[k]; let p = &mut self.p[k];
                for c in s.cars { let (dx, dz) = (p.x - c.x, p.z - c.z); if dx.abs() + dz.abs() > c.long * 1.5 + 2.0 { continue; } let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); let (a, b) = (dx * hx + dz * hz, -dx * hz + dz * hx); let (ea, eb) = (c.long + r - a.abs(), c.wide + r - b.abs()); if ea <= 0.0 || eb <= 0.0 { continue; } let up = c.y + c.top(a) + r - p.y; if up <= 0.0 { continue; } if up < 0.30 || up < ea.min(eb) { p.y += up; let d = *p - self.q[k]; self.q[k].x += d.x * 0.02; self.q[k].z += d.z * 0.02; } else if ea < eb { let q = ea * a.signum(); p.x += hx * q; p.z += hz * q; } else { let q = eb * b.signum(); p.x -= hz * q; p.z += hx * q; } }
                let y = s.floor(p.x, p.z) + r; let fall = (self.q[k].y - p.y) / H; let over = s.cars.iter().any(|c| c.stands && { let (dx, dz) = (p.x - c.x, p.z - c.z); let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); (dx * hx + dz * hz).abs() < c.long + r + 0.12 && (-dx * hz + dz * hx).abs() < c.wide + r + 0.12 }); if p.y < y + 2.2 && !over { let mut w = [p.x, p.z]; if s.st.resolve(&mut w, r).is_some() { let hit = (w[0] - p.x).hypot(w[1] - p.z) / H; self.hard = self.hard.max(hit.min(12.0)); (p.x, p.z) = (w[0], w[1]); self.q[k] = self.q[k].lerp(*p, 0.25); } }
                let y = s.floor(p.x, p.z).min(y + 0.3 - r) + r; if p.y < y { self.hard = self.hard.max(fall); p.y = y; let d = *p - self.q[k]; let g = self.grip; self.q[k].x += d.x * g; self.q[k].z += d.z * g; self.q[k].y = y + fall.min(0.0) * 0.0 - (fall * 0.12).min(1.0) * H; } }
        }
    }
}

// ---------- somebody who falls
// 0 hips 1 chest 2 neck 3 crown, 4 5 6 left shoulder elbow hand, 7 8 9 right, 10 11 12 left hip knee foot, 13 14 15 right
const AT: [usize; 16] = [PELVIS, CHEST, NECK, HEAD, ARM_L, FORE_L, 9, ARM_R, FORE_R, 13, THIGH_L, SHIN_L, FOOT_L, THIGH_R, SHIN_R, FOOT_R];
pub struct Fall { pub pts: Points, pub t: f32, still: f32, axis: [Vec3; 3], pub wait: f32 }
impl Fall {
    pub fn new(rigs: &Rigs, who: usize, j: &Joints, v: Vec3) -> Fall {
        let rest = &rigs.rigs[who].rest; let r = [0.13, 0.14, 0.07, 0.11, 0.08, 0.055, 0.05, 0.08, 0.055, 0.05, 0.1, 0.07, 0.06, 0.1, 0.07, 0.06]; let crown = |q: Quat, p: Vec3| p + q * Vec3::new(0.0, 0.17, -0.01); let mut now: Vec<Vec3> = AT.iter().map(|b| j.p[*b]).collect(); now[3] = crown(j.q[HEAD], j.p[HEAD]); let mut lie: Vec<Vec3> = AT.iter().map(|b| rest[*b]).collect(); lie[3] = crown(Quat::IDENTITY, rest[HEAD]);
        let mut p = Points::new(lie.clone(), r.to_vec(), 0.16); for (a, b) in [(0, 1), (1, 2), (2, 3), (2, 4), (2, 7), (1, 4), (1, 7), (4, 7), (4, 5), (5, 6), (7, 8), (8, 9), (0, 10), (0, 13), (10, 13), (10, 11), (11, 12), (13, 14), (14, 15)] { p.rod(a, b, 1.0); } for (a, b) in [(1, 10), (1, 13), (4, 10), (7, 13), (4, 13), (7, 10), (0, 2)] { p.rod(a, b, 0.22); } p.rod(3, 1, 0.35); p.rod(3, 4, 0.25); p.rod(3, 7, 0.25);
        let l = |a: usize, b: usize| lie[a].distance(lie[b]); for (a, b, k) in [(4, 6, 0.42), (7, 9, 0.42), (10, 12, 0.45), (13, 15, 0.45)] { p.apart.push((a, b, k * l(a, b))); } p.apart.extend([(11, 14, 0.13), (12, 15, 0.12), (6, 0, 0.2), (9, 0, 0.2), (6, 1, 0.2), (9, 1, 0.2), (11, 1, 0.34), (14, 1, 0.34), (5, 1, 0.2), (8, 1, 0.2)]);
        p.p = now.clone(); p.q = now; for (a, b) in [(6, 1), (9, 1), (12, 0), (15, 0), (5, 0), (8, 0), (11, 14)] { p.rod(a, b, -0.06); } for k in 0..16 { p.push(k, v); }
        let right = |a: usize, b: usize| (rest[AT[b]] - rest[AT[a]]).normalize(); Fall { pts: p, t: 0.0, still: 0.0, axis: [right(10, 13), right(4, 7), Vec3::ZERO], wait: 1.0 }
    }
    /// A blow at a height over the ground: what is near it goes first.
    pub fn blow(&mut self, y: f32, v: Vec3) { for k in 0..16 { let d = (self.pts.p[k].y - y).abs(); self.pts.push(k, v * (1.0 - d / 0.9).max(0.0)); } }
    pub fn step(&mut self, dt: f32, s: &Site) -> bool {
        self.t += dt; let soft = (1.0 - self.t / 2.5).clamp(0.12, 1.0); self.pts.step(dt, s, soft, |p| { let right = p[13] - p[10]; let up = p[1] - p[0]; let f = up.cross(right).normalize_or_zero(); // f: where the belly points
            for (a, b, c, way) in [(10, 11, 12, 1.0f32), (13, 14, 15, 1.0), (4, 5, 6, -1.0), (7, 8, 9, -1.0)] { let d = (p[b] - (p[a] + p[c]) * 0.5).dot(f) * way; if d < 0.01 { let k = f * way * (0.01 - d) * 0.3; p[b] += k; p[a] -= k * 0.5; p[c] -= k * 0.5; } } });
        if self.pts.speed() < 0.45 { self.still += dt; } else { self.still = 0.0; } self.t > 0.9 && self.still > self.wait || self.t > 7.0 + self.wait
    }
    pub fn joints(&self, rigs: &Rigs, who: usize) -> Joints {
        let p = &self.pts.p; let rest = &rigs.rigs[who].rest; let r = |k: usize| rest[AT[k]]; let frame = |x: Vec3, y: Vec3| { let y = y.normalize_or(Vec3::Y); let x = (x - y * x.dot(y)).normalize_or(y.any_orthonormal_vector()); Mat3::from_cols(x, y, x.cross(y)) }; let turn = |x: Vec3, y: Vec3, x0: Vec3, y0: Vec3| Quat::from_mat3(&(frame(x, y) * frame(x0, y0).transpose())); let arc = |q: Quat, now: Vec3, was: Vec3| Quat::from_rotation_arc((q * was).normalize_or(Vec3::Y), now.normalize_or(Vec3::Y)) * q;
        let hips = turn(p[13] - p[10], p[1] - p[0], self.axis[0], r(1) - r(0)); let chest = turn(p[7] - p[4], p[2] - p[0], self.axis[1], r(2) - r(0)); let mut q = [Quat::IDENTITY; B]; q[0] = hips; q[1] = hips.slerp(chest, 0.35); q[2] = hips.slerp(chest, 0.7); q[3] = chest; let head = arc(chest, p[3] - p[2], Vec3::new(0.0, rest[HEAD].y + 0.17 - rest[NECK].y, rest[HEAD].z - 0.01 - rest[NECK].z)); q[4] = chest.slerp(head, 0.6); q[5] = head; (q[6], q[10]) = (chest, chest);
        for (a, b, c, k) in [(4, 5, 6, ARM_L), (7, 8, 9, ARM_R)] { q[k] = arc(chest, p[b] - p[a], r(b) - r(a)); q[k + 1] = arc(q[k], p[c] - p[b], r(c) - r(b)); q[k + 2] = q[k + 1]; } for (a, b, c, k) in [(10, 11, 12, THIGH_L), (13, 14, 15, THIGH_R)] { q[k] = arc(hips, p[b] - p[a], r(b) - r(a)); q[k + 1] = arc(q[k], p[c] - p[b], r(c) - r(b)); q[k + 2] = q[k + 1] * Quat::from_rotation_x(-0.45); q[k + 3] = q[k + 2]; } for (b, a) in [(22, 9), (23, 9), (24, 13), (25, 13)] { q[b] = q[a] * Quat::from_rotation_x(0.35); }
        let mut j = Joints { p: [p[0]; B], q }; for b in 1..B { let a = rigs.parents[b]; j.p[b] = j.p[a] + j.q[a] * (rest[b] - rest[a]); } j
    }
}

/// Somebody who fell, or is getting up again.
pub enum State { Falling(Fall), Rising(f32, Pose, bool) }
pub struct Body { pub who: usize, pub look: u16, pub at: Vec3, pub yaw: f32, pub state: State }
impl Body {
    pub fn fall(rigs: &Rigs, who: usize, look: u16, j: &Joints, v: Vec3, wait: f32) -> Body { let mut f = Fall::new(rigs, who, j, v); f.wait = wait; Body { who, look, at: j.p[0], yaw: 0.0, state: State::Falling(f) } }
    pub fn lies(&self) -> bool { matches!(self.state, State::Falling(_)) }
    /// True once they stand on their feet again.
    pub fn step(&mut self, dt: f32, s: &Site, rigs: &Rigs) -> bool {
        match &mut self.state {
            State::Falling(f) => { let up = f.step(dt, s); self.at = f.pts.p[0]; if up { let j = f.joints(rigs, self.who); let p = &f.pts.p; let belly = (p[1] - p[0]).cross(p[13] - p[10]); let back = belly.y > 0.0; let d = p[1] - p[0]; let mut yaw = d.x.atan2(-d.z); if back { yaw += PI; } let mut w = [p[0].x, p[0].z]; s.st.resolve(&mut w, 0.3); self.at = Vec3::new(w[0], s.floor(w[0], w[1]), w[1]); self.yaw = yaw; self.state = State::Rising(0.0, rigs.local(&j, self.at, yaw), back); } false }
            State::Rising(t, ..) => { *t += dt; self.at.y = s.floor(self.at.x, self.at.z); *t > 1.65 }
        }
    }
    pub fn joints(&self, rigs: &Rigs) -> Joints {
        match &self.state { State::Falling(f) => f.joints(rigs, self.who), State::Rising(t, from, back) => { let ease = |a: f32, b: f32| { let k = ((t - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }; let idle = rigs.pose(self.who, &Doing::default()); let leg = rigs.leg(self.who); // over a crouch with the hands on the ground
                let mut low = idle; low.squat(1.0, leg); low.bend(1, if *back { -0.25 } else { -0.7 }, 0.0, 0.0); low.bend(ARM_L, 0.9, 0.0, -0.15); low.bend(ARM_R, if *back { -0.4 } else { 0.9 }, 0.0, 0.15); low.bend(HEAD, 0.3, 0.0, 0.0); let mut p = from.mix(&low, ease(0.0, 0.75)); if *t > 0.7 { p = p.mix(&idle, ease(0.7, 1.65)); } rigs.joints(self.who, &p, self.at, self.yaw) } }
    }
}

// ---------- things that get knocked over
/// A box round a thing; the thing is drawn where the box is.
pub struct Loose { pub pts: Points, size: Vec3, pub model: u16, pub tint: u32, scale: [f32; 2], pub age: f32, sleep: f32, pub own: bool }
impl Loose {
    pub fn new(model: u16, at: Vec3, yaw: f32, half: Vec3, tint: u32, scale: [f32; 2], heavy: u8, v: Vec3) -> Loose { let q = Quat::from_rotation_y(-yaw); let r = 0.03; let h = (half - r).max(Vec3::splat(0.02)); let p: Vec<Vec3> = (0..8).map(|k| at + q * Vec3::new(if k & 1 > 0 { h.x } else { -h.x }, if k & 2 > 0 { h.y * 2.0 + r } else { r }, if k & 4 > 0 { h.z } else { -h.z })).collect(); let mut pts = Points::new(p, vec![r; 8], if heavy > 1 { 0.2 } else { 0.10 }); for a in 0..8 { for b in a + 1..8 { pts.rod(a, b, 0.9); } } for k in 0..8 { let up = if k & 2 > 0 { 1.25 } else { 0.8 }; pts.push(k, v * up); } Loose { pts, size: h, model, tint, scale, age: 0.0, sleep: 0.0, own: false } }
    /// Pushes its upper half to one side, so that it tips over.
    pub fn lean(&mut self, v: Vec3) { for k in 0..8 { if k & 2 > 0 { self.pts.push(k, v); } } }
    pub fn step(&mut self, dt: f32, s: &Site) { self.age += dt; if self.sleep > 1.0 && !s.cars.iter().any(|c| (c.x - self.pts.p[0].x).hypot(c.z - self.pts.p[0].z) < c.long + self.size.max_element() * 2.0 + 0.6) { return; } self.pts.step(dt, s, 1.0, |_| {}); if self.pts.speed() < 0.3 { self.sleep += dt; } else { self.sleep = 0.0; } }
    /// How it lies: its turn, and where the middle of its foot is.
    pub fn place(&self) -> (Quat, Vec3) { let p = &self.pts.p; let sum = |a: usize| -> Vec3 { (0..8).map(|k| if k & a > 0 { p[k] } else { -p[k] }).sum() }; let y = sum(2).normalize_or(Vec3::Y); let x = sum(1); let x = (x - y * x.dot(y)).normalize_or(y.any_orthonormal_vector()); let q = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))); (q, self.pts.mid() - y * self.size.y) }
    pub fn mesh(&self, part: &(Vec<V>, Vec<u32>), from: Vec3, v: &mut Vec<V>, i: &mut Vec<u32>) { let (q, at) = self.place(); turned(part, q, at - from, Vec3::new(self.scale[0], self.scale[1], self.scale[0]), self.tint, v, i); }
}
/// A thing turned any way, its paint in the colour it has.
pub fn turned(part: &(Vec<V>, Vec<u32>), q: Quat, at: Vec3, s: Vec3, tint: u32, v: &mut Vec<V>, i: &mut Vec<u32>) {
    { let m = Mat3::from_quat(q); let o = v.len() as u32; let t = [0, 8, 16].map(|k| ((tint >> k) & 255) as f32 / 255.0); v.extend(part.0.iter().map(|w| { let d = Vec3::new((w.nm as u8 as i8) as f32, ((w.nm >> 8) as u8 as i8) as f32, ((w.nm >> 16) as u8 as i8) as f32) / 127.0; let mat = w.nm >> 24; let col = if mat == 9 { (0..3).fold(w.col & 0xff000000, |c, k| c | ((((w.col >> (8 * k)) & 255) as f32 * t[k]) as u32) << (8 * k)) } else { w.col }; V { pos: (at + m * (Vec3::from(w.pos) * s)).to_array(), nm: nm((m * d).to_array(), mat), col, uv: w.uv } })); i.extend(part.1.iter().map(|k| k + o)); }
}
/// A knee that gives: springs towards 0 after a landing.
#[derive(Clone, Copy, Default)] pub struct Spring { pub x: f32, pub v: f32 }
impl Spring { pub fn step(&mut self, dt: f32) { let a = -self.x * 190.0 - self.v * 21.0; self.v += a * dt; self.x = (self.x + self.v * dt).max(-0.05); if self.x < 0.0 { self.x = damp(self.x, 0.0, 20.0, dt); } } }
/// Turns a bone that lay along `was` so that it points along `now`.
pub fn arc(q: Quat, now: Vec3, was: Vec3) -> Quat { Quat::from_rotation_arc((q * was).normalize_or(Vec3::Y), now.normalize_or(Vec3::Y)) * q }
/// Two bones that reach a point, their joint towards a side: where the joint and the end come to be.
pub fn bend(a: Vec3, to: Vec3, l1: f32, l2: f32, out: Vec3) -> (Vec3, Vec3) { let d = to - a; let l = d.length().clamp(0.05, (l1 + l2) * 0.998); let d = d.normalize_or(Vec3::NEG_Y); let c = ((l1 * l1 + l * l - l2 * l2) / (2.0 * l1 * l)).clamp(-1.0, 1.0); let side = (out - d * out.dot(d)).normalize_or(Vec3::X); (a + d * (l1 * c) + side * (l1 * (1.0 - c * c).sqrt()), a + d * l) }
