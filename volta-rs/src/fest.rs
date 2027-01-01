// Those whom the others come to see: rappers, fiddlers, skaters, bands, kings. What they hold and how their hands move with it. And Sant Jordi, with its roses and books on every pavement.
use crate::body::{Joints, Rigs};
use crate::folk::on;
use crate::game::{play::ball, Game};
use crate::metro::Mesh;
use crate::models::{nm, rgba, Inst, V};
use crate::world::{hash, Streets};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// A part in a show: its number, what they do, where from the middle, which way they look, how high they stand, and who can play it.
pub struct Role { pub spot: u16, pub gest: &'static str, pub at: [f32; 2], pub yaw: f32, pub up: f32, pub cast: &'static [&'static str] }
/// Where the performers' numbers begin.
pub const FIRST: u16 = 500; pub const STAGE: f32 = 0.5;
/// Who performs. beat: the street has a rapper and a beatboxer now, not a violin.
pub fn troupe(id: u8, beat: bool) -> Vec<Role> {
    let r = |n: u16, gest, x: f32, z: f32, yaw: f32, up: f32, cast| Role { spot: FIRST + n, gest, at: [x, z], yaw, up, cast };
    const LADS: &[&str] = &["student_m", "skater"]; const BAND: &[&str] = &["student_m", "student_f", "linen", "polo"]; const OLD: &[&str] = &["old", "polo", "office"];
    match id {
        on::BUSKER if beat => vec![r(0, "rap", -0.6, -0.1, -0.25, 0.0, &["skater"]), r(1, "beatbox", 0.6, 0.15, 0.2, 0.0, &["student_m"])],
        on::BUSKER => vec![r(10, "fiddle", 0.0, 0.0, 0.0, 0.0, &["student_f"])],
        on::SKATERS => (0..5).map(|k| r(k, "skate", 0.0, 0.0, 0.0, 0.0, LADS)).collect(),
        on::TOUR => vec![r(0, "guide", 0.0, 0.0, 0.0, 0.0, &["office_woman"])],
        on::CONCERT => vec![r(0, "rap", 0.0, -1.1, 0.0, STAGE, &["student_f"]), r(1, "guitar", -1.7, -0.5, -0.3, STAGE, LADS), r(2, "guitar", 1.7, -0.5, 0.3, STAGE, BAND), r(3, "drum", 0.0, 0.9, 0.0, STAGE, LADS)],
        on::SWING => vec![r(0, "guitar", -0.8, 0.2, -0.5, 0.0, BAND), r(1, "flute", 0.8, 0.2, 0.5, 0.0, BAND), r(2, "drum", 0.0, 0.8, 0.0, 0.0, LADS)],
        on::SARDANA => (0..5).map(|k| r(k, if k == 2 { "drum" } else { "flute" }, k as f32 * 1.1 - 2.2, -10.0, PI, 0.0, OLD)).collect(),
        on::GIANTS => vec![r(0, "flute", -1.2, -3.6, 0.0, 0.0, BAND), r(1, "drum", 0.0, -3.9, 0.0, 0.0, BAND), r(2, "flute", 1.2, -3.6, 0.0, 0.0, BAND)],
        on::DEVILS => (0..4).map(|k| r(k, "devil", 0.0, 0.0, 0.0, 0.0, LADS)).collect(),
        on::KINGS => (0..3).map(|k| r(k, "king", k as f32 * 1.5 - 1.5, 0.0, 0.0, 1.0, &["old_man", "suit_man", "polo_man"])).collect(),
        on::PIGEONS => vec![r(0, "feed", 0.0, 0.0, 0.0, 0.0, &["old_woman"])],
        on::PETANCA => vec![r(0, "bowl", 0.0, 4.6, 0.0, 0.0, &["old_man"])],
        // behind the stalls of the Christmas fair: decorate() in play.rs sets those
        on::FAIR => (0..12).map(|k| { let a = k as f32 / 12.0 * TAU + 0.2; let q = 12.0 * if k % 2 == 0 { 0.62 } else { 1.05 }; r(k, if k % 3 == 0 { "talk" } else { "hip" }, a.cos() * q, a.sin() * q + 0.95, 0.0, 0.0, &["old", "mum", "polo", "linen"]) }).collect(),
        _ => Vec::new(),
    }
}
/// The skaters go to and fro in lanes across the square, and jump on the way. From the middle: where, how high, and how far round the board has flipped.
pub const LANES: f32 = 2.5;
pub fn skate(k: usize, now: f64) -> ([f32; 2], f32, f32) {
    let p = 6.4 + 0.7 * k as f64; let n = now / p + k as f64 * 0.37; let s = n.fract() as f32; let go = n.floor() as i64; let e = (s / 0.82).min(1.0); let u = e * e * (3.0 - 2.0 * e); let x = (u * 2.0 - 1.0) * 7.0 * if go % 2 == 0 { 1.0 } else { -1.0 }; let o = (k as f32 - 3.0) * 1.75;
    let q = ((s - 0.36) / 0.085).clamp(0.0, 1.0); let jumps = hash(go as i32, k as i32) < 0.7; let up = if jumps { (q * PI).sin() * 0.52 } else { 0.0 }; let flip = if jumps && (go + k as i64) % 3 == 0 { q * TAU } else { 0.0 };
    let (c, z) = (LANES.cos(), LANES.sin()); ([c * x - z * o, z * x + c * o], up, flip)
}
/// The devils run round under their sparks. Shared with those: play.rs.
pub fn devil(k: usize, now: f64) -> ([f32; 2], f32) { let g = (now * 0.35).rem_euclid(std::f64::consts::TAU) as f32 + k as f32 * PI / 2.0; ([g.cos() * 4.5, g.sin() * 4.5], g + PI) }
/// How far the bowler is with a throw, 0 to 1, and which throw it is.
pub fn bowl(t: f32) -> (f32, i32) { let n = t / 6.5; (n.fract(), n.floor() as i32) }

/// Moves the hands to what they hold. k: how much of the gesture there is.
pub fn hands(rigs: &Rigs, who: usize, g: &str, k: f32, t: f32, yaw: f32, j: &mut Joints) {
    let r = Quat::from_rotation_y(-yaw); let h = rigs.rigs[who].h / 1.75; let w = |x: f32, y: f32, z: f32| r * Vec3::new(x, y, z) * h; let (chest, head) = (j.p[3], j.p[5]); let mouth = head + w(0.0, 0.05, -0.12); let was = *j; let mut to = |s: f32, p: Vec3| rigs.reach(who, j, s, p, k, yaw);
    match g {
        "rap" => { to(1.0, mouth + w(0.07, -0.10, -0.12)); to(-1.0, chest + w(-0.24 - 0.12 * (t * 3.1).sin(), 0.04 + 0.16 * (t * 6.2).sin(), -0.40 - 0.06 * (t * 4.3).cos())); }
        "beatbox" => { to(1.0, mouth + w(0.07, -0.05, -0.10)); to(-1.0, mouth + w(-0.08, -0.06, -0.11 - 0.02 * (t * 12.0).sin())); }
        "guitar" => { let (c, n) = guitar(&was, r, h); to(-1.0, c + n * (0.50 + 0.06 * (t * 0.9).sin().signum()) * h + w(0.0, -0.05, -0.02)); to(1.0, c + w(0.06, 0.05 + 0.07 * (t * 12.6).sin(), -0.07)); }
        "fiddle" => { let (o, out, m, across) = fiddle(&was, r, h); to(-1.0, o + out * 0.40 * h + w(-0.01, -0.06, 0.02)); to(1.0, m + across * (0.30 + 0.17 * (t * 5.4).sin()) * h); }
        "drum" => { let c = drum(&was, r, h); for s in [-1.0f32, 1.0] { to(s, c + w(0.15 * s, 0.13 + 0.12 * (t * 12.6 + s * 1.57).sin().max(0.0), 0.10)); } }
        "flute" => { let d = w(0.0, -0.74, -0.67); for (s, q) in [(-1.0, 0.24), (1.0, 0.40)] { to(s, mouth + d * q + w(0.05 * s, -0.02, 0.03)); } }
        "brolly" => to(1.0, chest + w(0.13, 0.05 + 0.008 * (t * 1.9).sin(), -0.25)),
        "pat" => to(1.0, chest + w(0.10, -0.42, -0.50 - 0.09 * (t * 5.5).sin())),
        // a hand into the bag, out to the side, and a wide throw
        "feed" => { let (_, u, _) = crate::game::pigeons::handful(t); let e = |a: f32, b: f32| { let k = ((u - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }; let bag = chest + w(-0.10, -0.24, -0.27); to(-1.0, bag + w(-0.05, -0.03, 0.02)); let back = chest + w(0.34, -0.20, 0.02); let out = chest + w(0.20 - 0.42 * e(0.50, 0.64), 0.00 + 0.10 * (e(0.46, 0.60) * PI).sin(), -0.50); let p = (bag + w(0.02, 0.07, -0.02)).lerp(back, e(0.30, 0.44)).lerp(out, e(0.45, 0.58)).lerp(bag + w(0.02, 0.07, -0.02), e(0.72, 0.95)); to(1.0, p); }
        "guide" => to(1.0, head + w(0.22, 0.24 + 0.02 * (t * 1.7).sin(), -0.10)),
        "devil" => to(1.0, head + w(0.20, 0.26, -0.12)),
        "king" => to(1.0, head + w(0.28 + 0.07 * (t * 3.4).sin(), 0.14, -0.14)),
        "skate" => for s in [-1.0f32, 1.0] { to(s, chest + w(0.50 * s, -0.10 + 0.10 * (t * 1.9 + s).sin(), -0.10)); },
        "stretch" => if (t * 0.11).fract() < 0.5 { to(1.0, head + w(-0.10, 0.30, -0.02)); to(-1.0, chest + w(-0.22, -0.36, -0.04)); } else { for s in [-1.0f32, 1.0] { to(s, chest + w(0.10 * s, -0.42, -0.34)); } },
        "bowl" => { let (s, _) = bowl(t); let a = if s < 0.10 { -s * 9.0 } else if s < 0.16 { -0.9 + (s - 0.10) * 42.0 } else { 1.6 - ((s - 0.16) * 5.0).min(1.0) * 1.4 }; to(1.0, j11(chest, &w) + w(0.02, -a.cos() * 0.52, -a.sin() * 0.52)); }
        "rose" => to(1.0, chest + w(0.13, -0.05, -0.27)),
        "offer" => { to(1.0, chest + w(0.12, -0.02, -0.42 - 0.07 * (t * 1.3).sin())); to(-1.0, chest + w(-0.20, -0.26, -0.26)); }
        "read" => for s in [-1.0f32, 1.0] { to(s, chest + w(0.12 * s, -0.10, -0.29)); },
        _ => {}
    }
}
fn j11(chest: Vec3, w: &impl Fn(f32, f32, f32) -> Vec3) -> Vec3 { chest + w(0.18, 0.10, 0.0) }
fn guitar(j: &Joints, r: Quat, h: f32) -> (Vec3, Vec3) { (j.p[3] + r * Vec3::new(0.07, -0.24, -0.21) * h, r * Vec3::new(-0.90, 0.40, -0.12).normalize()) }
fn drum(j: &Joints, r: Quat, h: f32) -> Vec3 { j.p[3] + r * Vec3::new(0.0, -0.36, -0.38) * h }
fn fiddle(j: &Joints, r: Quat, h: f32) -> (Vec3, Vec3, Vec3, Vec3) { let o = j.p[3] + r * Vec3::new(-0.09, 0.15, -0.10) * h; let out = r * Vec3::new(-0.60, 0.05, -0.80).normalize(); (o, out, o + out * 0.24 * h + Vec3::Y * 0.055, r * Vec3::new(0.80, -0.22, -0.56).normalize()) }

/// Things drawn as they are held.
pub struct Draw<'a> { pub v: &'a mut Vec<V>, pub i: &'a mut Vec<u32>, pub from: Vec3 }
impl Draw<'_> {
    pub fn block(&mut self, c: Vec3, q: Quat, s: [f32; 3], mat: u32, col: [f32; 3]) { for a in 0..3 { for d in [-1.0f32, 1.0] { let mut n = Vec3::ZERO; n[a] = d; let (b, e) = ((a + 1) % 3, (a + 2) % 3); let o = self.v.len() as u32; for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let mut p = Vec3::ZERO; p[a] = d * s[a]; p[b] = x * s[b]; p[e] = y * s[e]; self.v.push(V { pos: (c - self.from + q * p).to_array(), nm: nm((q * n).to_array(), mat), col: rgba(col, 1.0), uv: 0 }); } self.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); } } }
    /// Something round from a to b, thicker at one end if need be, with its two lids.
    pub fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, mat: u32, col: [f32; 3]) {
        const N: usize = 10; let d = (b - a).normalize_or(Vec3::Y); let x = d.any_orthonormal_vector(); let y = d.cross(x); let o = self.v.len() as u32; let c = rgba(col, 1.0); let (a, b) = (a - self.from, b - self.from);
        for k in 0..=N { let g = k as f32 / N as f32 * TAU; let n = x * g.cos() + y * g.sin(); for (p, r) in [(a, ra), (b, rb)] { self.v.push(V { pos: (p + n * r).to_array(), nm: nm(n.to_array(), mat), col: c, uv: 0 }); } } for k in 0..N as u32 { let q = o + k * 2; self.i.extend([q, q + 1, q + 3, q, q + 3, q + 2]); }
        for (p, r, n) in [(a, ra, -d), (b, rb, d)] { let o = self.v.len() as u32; for k in 0..N { let g = k as f32 / N as f32 * TAU; self.v.push(V { pos: (p + (x * g.cos() + y * g.sin()) * r).to_array(), nm: nm(n.to_array(), mat), col: c, uv: 0 }); } for k in 1..N as u32 - 1 { self.i.extend([o, o + k, o + k + 1]); } }
    }
    pub fn orb(&mut self, c: Vec3, r: f32, col: [f32; 3]) { ball(self.v, self.i, c - self.from, r, col); }
    fn rose(&mut self, a: Vec3, up: Vec3) { self.tube(a, a + up * 0.30, 0.005, 0.005, 0, [0.05, 0.20, 0.04]); self.orb(a + up * 0.32, 0.032, [0.55, 0.01, 0.02]); self.block(a + up * 0.16 + Vec3::X * 0.02, Quat::IDENTITY, [0.022, 0.004, 0.012], 0, [0.06, 0.25, 0.05]); }
}
const WOOD: [f32; 3] = [0.42, 0.16, 0.05]; const BLACK: [f32; 3] = [0.02, 0.02, 0.022]; const STEEL: [f32; 3] = [0.5, 0.5, 0.52]; const GOLD: [f32; 3] = [0.75, 0.50, 0.08];
/// What goes with a gesture. at: their feet; id: who they are, so that not all have the same; flip: of the board.
pub fn props(g: &str, h: f32, j: &Joints, at: Vec3, yaw: f32, t: f32, id: u32, flip: f32, d: &mut Draw) {
    let r = Quat::from_rotation_y(-yaw); let w = |x: f32, y: f32, z: f32| r * Vec3::new(x, y, z) * h; let (lh, rh) = (hold(j, -1.0), hold(j, 1.0)); let mouth = j.p[5] + w(0.0, 0.05, -0.12); let tint = |k: i32| hash(id as i32, k);
    match g {
        "rap" | "beatbox" => { let n = (mouth - rh).normalize_or(Vec3::Y); let tip = mouth - n * 0.045; d.tube(tip - n * 0.17, tip - n * 0.02, 0.012, 0.017, 0, BLACK); d.orb(tip - n * 0.01, 0.026, [0.25, 0.25, 0.27]); }
        "guitar" => { let (c, n) = guitar(j, r, h); let out = r * Vec3::new(0.0, 0.1, -1.0).normalize(); let q = Quat::from_mat3(&glam::Mat3::from_cols(n, out.cross(n).normalize(), n.cross(out.cross(n)).normalize())); let col = [[0.50, 0.03, 0.03], [0.55, 0.27, 0.07], [0.04, 0.14, 0.35]][(tint(3) * 2.99) as usize]; for (x, s) in [(-0.13, 0.17), (0.08, 0.13)] { d.tube(c + n * x - out * 0.03, c + n * x + out * 0.03, s, s, 2, col); } d.block(c + n * 0.40, q, [0.32, 0.026, 0.014], 0, WOOD); d.block(c + n * 0.76, q, [0.07, 0.04, 0.012], 0, BLACK); d.tube(c + out * 0.031 - n * 0.02, c + out * 0.034 - n * 0.02, 0.045, 0.045, 0, BLACK); }
        "fiddle" => { let (o, out, m, across) = fiddle(j, r, h); let up = across.cross(out).normalize(); let up = if up.y < 0.0 { -up } else { up }; for (x, s) in [(0.08, 0.095), (0.24, 0.078)] { d.tube(o + out * x - up * 0.02, o + out * x + up * 0.02, s, s, 2, [0.36, 0.11, 0.03]); } d.tube(o + out * 0.28 + up * 0.03, o + out * 0.58 + up * 0.03, 0.014, 0.011, 0, BLACK); d.orb(o + out * 0.60 + up * 0.03, 0.02, [0.30, 0.09, 0.03]); let q = across * (0.30 + 0.17 * (t * 5.4).sin()) * h; d.tube(m + q, m + q - across * 0.70, 0.006, 0.004, 0, [0.62, 0.50, 0.38]); }
        "drum" => { let c = drum(j, r, h); d.tube(c - Vec3::Y * 0.22, c, 0.21, 0.21, 2, [0.45, 0.03, 0.04]); d.tube(c, c + Vec3::Y * 0.015, 0.205, 0.205, 0, [0.82, 0.80, 0.74]); d.tube(c - Vec3::Y * 0.02, c + Vec3::Y * 0.005, 0.218, 0.218, 3, STEEL); for (s, p) in [(-1.0, lh), (1.0, rh)] { let q = w(-0.10 * s, -0.09, -0.16); d.tube(p, p + q, 0.009, 0.007, 0, [0.72, 0.52, 0.30]); } }
        "flute" => { let n = w(0.0, -0.74, -0.67); d.tube(mouth + n * 0.02, mouth + n * 0.52, 0.012, 0.020, 0, [0.12, 0.05, 0.02]); d.tube(mouth + n * 0.52, mouth + n * 0.60, 0.022, 0.045, 3, GOLD); }
        "brolly" => super::game::alive::canopy(d, rh, r * Quat::from_rotation_x(-0.10) * Quat::from_rotation_z(0.10 + 0.03 * (t * 1.3).sin()), 2, super::game::alive::cloth(id), 0.011),
        "feed" => { let q = r * Quat::from_rotation_x(0.1); let c = lh + w(0.05, 0.02, -0.03); d.block(c, q, [0.085, 0.10, 0.055], 0, [0.52, 0.38, 0.22]); d.block(c + w(0.0, 0.10, 0.0), q, [0.075, 0.012, 0.046], 0, [0.70, 0.56, 0.34]); let (_, u, _) = crate::game::pigeons::handful(t); if (0.16..0.52).contains(&u) { d.orb(rh - w(0.0, 0.03, 0.02), 0.022, [0.74, 0.60, 0.36]); } }
        "guide" => { d.tube(rh - Vec3::Y * 0.12, rh + Vec3::Y * 0.62, 0.010, 0.008, 3, STEEL); let q = r * Quat::from_rotation_y((t * 2.3).sin() * 0.25); d.block(rh + Vec3::Y * 0.50 + q * Vec3::new(0.17, 0.0, 0.0), q, [0.16, 0.11, 0.004], 0, [0.85, 0.30, 0.02]); }
        "devil" => { d.tube(rh - Vec3::Y * 0.45, rh + Vec3::Y * 0.62, 0.016, 0.016, 0, WOOD); d.orb(rh + Vec3::Y * 0.65, 0.06, [0.9, 0.35, 0.05]); let c = j.p[5]; d.orb(c + w(0.0, 0.10, 0.015), 0.125 * h, [0.35, 0.01, 0.01]); for s in [-1.0f32, 1.0] { d.tube(c + w(0.07 * s, 0.18, -0.02), c + w(0.13 * s, 0.33, -0.05), 0.026, 0.004, 0, BLACK); } }
        "king" => { let c = j.p[5] + w(0.0, 0.15, 0.0); let cloak = [[0.42, 0.02, 0.05], [0.05, 0.10, 0.40], [0.04, 0.26, 0.10]][id as usize % 3]; d.tube(c, c + Vec3::Y * 0.07, 0.108 * h, 0.115 * h, 3, GOLD); for k in 0..7 { let a = k as f32 / 7.0 * TAU; let p = c + Vec3::new(a.cos(), 0.0, a.sin()) * 0.112 * h; d.tube(p + Vec3::Y * 0.06, p + Vec3::Y * 0.14, 0.022, 0.002, 3, GOLD); } let s = j.p[3] + w(0.0, 0.12, 0.10); d.block(s + w(0.0, -0.58, 0.08), r * Quat::from_rotation_x(-0.10), [0.27 * h, 0.62 * h, 0.018], 0, cloak); d.tube(s + w(0.0, -0.02, -0.08), s + w(0.0, 0.05, -0.08), 0.20 * h, 0.13 * h, 0, [0.85, 0.83, 0.78]); }
        "skate" => { let c = at + Vec3::Y * 0.095; let along = r * Quat::from_rotation_y(PI / 2.0); let q = along * Quat::from_rotation_z(flip); let col = [[0.50, 0.10, 0.05], [0.05, 0.25, 0.42], [0.45, 0.38, 0.08], [0.10, 0.30, 0.14]][(tint(4) * 3.99) as usize]; d.block(c, q, [0.10, 0.007, 0.28], 0, BLACK); d.block(c - q * Vec3::Y * 0.010, q, [0.097, 0.004, 0.275], 2, col); for s in [-1.0f32, 1.0] { d.block(c + q * Vec3::new(0.0, 0.022, 0.335 * s), q * Quat::from_rotation_x(-0.42 * s), [0.092, 0.007, 0.065], 0, BLACK); for x in [-1.0f32, 1.0] { let p = c + q * Vec3::new(0.075 * x, -0.062, 0.21 * s); let a = q * Vec3::X * 0.018; d.tube(p - a, p + a, 0.029, 0.029, 0, [0.80, 0.78, 0.70]); } d.block(c + q * Vec3::new(0.0, -0.045, 0.21 * s), q, [0.065, 0.014, 0.018], 3, STEEL); } }
        "bowl" => { let (s, _) = bowl(t); if s < 0.145 || s > 0.75 { d.orb(rh + w(0.0, -0.03, -0.02), 0.04, [0.55, 0.57, 0.62]); } }
        "rose" => d.rose(rh - w(0.0, 0.10, 0.0), (Vec3::Y + r * Vec3::new(-0.15, 0.0, -0.35)).normalize()),
        "offer" => d.rose(rh - w(0.0, 0.06, 0.0), (Vec3::Y + r * Vec3::new(0.0, 0.0, -0.8)).normalize()),
        "read" => { let c = (lh + rh) * 0.5 + w(0.0, 0.05, -0.02); let col = COVERS[(tint(5) * 7.99) as usize]; for s in [-1.0f32, 1.0] { let q = r * Quat::from_rotation_x(-0.75) * Quat::from_rotation_y(-0.22 * s); let p = c + q * Vec3::new(0.075 * s, 0.0, 0.0); d.block(p, q, [0.075, 0.108, 0.004], 0, col); d.block(p + q * Vec3::Z * 0.007, q, [0.070, 0.102, 0.004], 0, [0.82, 0.79, 0.70]); } }
        _ => {}
    }
}
/// The middle of a closed hand.
pub fn hold(j: &Joints, s: f32) -> Vec3 { let (h, f) = if s < 0.0 { (9, 22) } else { (13, 24) }; j.p[h].lerp(j.p[f], 0.8) }
const COVERS: [[f32; 3]; 8] = [[0.55, 0.05, 0.05], [0.05, 0.16, 0.40], [0.70, 0.52, 0.08], [0.06, 0.30, 0.16], [0.75, 0.72, 0.64], [0.30, 0.08, 0.32], [0.80, 0.32, 0.06], [0.08, 0.09, 0.11]];

// ---------- Sant Jordi
/// A stall on the pavement. kind: 0 roses under an awning, 1 a small table with roses, 2 books. Its front is towards -z, whoever sells stands at +z.
#[derive(Clone, Copy, Debug)] pub struct Stall { pub x: f32, pub z: f32, pub yaw: f32, pub kind: u8, pub key: u32 }
impl Stall {
    pub fn at(&self, x: f32, z: f32) -> [f32; 2] { let (s, c) = self.yaw.sin_cos(); [self.x + x * c - z * s, self.z + x * s + z * c] }
    pub fn half(&self) -> [f32; 2] { if self.kind == 1 { [0.62, 0.36] } else { [1.12, 0.45] } }
    /// How many come to look.
    pub fn guests(&self) -> u32 { let r = hash(self.key as i32, 71); if self.kind == 1 { (r * 2.6) as u32 } else { 1 + (r * 3.0) as u32 } }
    /// Keeps somebody of radius r out; gives the way out.
    pub fn out(&self, p: [f32; 2], r: f32) -> Option<[f32; 2]> { let (dx, dz) = (p[0] - self.x, p[1] - self.z); if dx.abs() + dz.abs() > 3.5 { return None; } let (s, c) = self.yaw.sin_cos(); let (a, b) = (dx * c + dz * s, -dx * s + dz * c); let [w, d] = self.half(); let (w, d) = (w + r, d + r); if a.abs() >= w || b.abs() >= d { return None; } let (a, b) = if w - a.abs() < d - b.abs() { (w * if a < 0.0 { -1.0 } else { 1.0 }, b) } else { (a, d * if b < 0.0 { -1.0 } else { 1.0 }) }; Some(self.at(a, b)) }
}
pub fn stall(kind: u8) -> (Vec<V>, Vec<u32>) {
    let mut m = Mesh { v: Vec::new(), i: Vec::new() }; let (red, gold) = ([0.60, 0.015, 0.02], [0.80, 0.52, 0.03]); let [w, d] = if kind == 1 { [0.60, 0.32] } else { [1.10, 0.42] }; let r = |k: i32| hash(k, 700 + kind as i32); let n = std::cell::Cell::new(0); let r2 = || { n.set(n.get() + 1); r(n.get()) };
    // the table and its cloth, in the stripes of the flag for the roses
    m.block([-w, 0.76, -d], [w, 0.80, d], 0, [0.55, 0.44, 0.30], 1.0); let y = if kind == 1 { 0.42 } else { 0.10 };
    if kind == 2 { m.block([-w - 0.01, y, -d - 0.012], [w + 0.01, 0.785, -d], 0, [0.05, 0.13, 0.24], 1.0); } else { for k in 0..9 { let e = (0.795 - y) / 9.0; m.block([-w - 0.01, y + e * k as f32, -d - 0.012], [w + 0.01, y + e * (k + 1) as f32, -d], 0, if k % 2 == 0 { gold } else { red }, 1.0); } } for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let (x, z) = (x * (w - 0.05), z * (d - 0.05)); m.bar(Vec3::new(x, 0.0, z), Vec3::new(x, 0.77, z), 0.02, 3, [0.3; 3]); }
    if kind != 1 { for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { m.bar(Vec3::new(x * 1.14, 0.0, z * 0.62), Vec3::new(x * 1.14, 2.35 - z * 0.12, z * 0.62), 0.022, 3, [0.55; 3]); }
        for k in 0..8 { let (a, b) = (-1.24 + 0.31 * k as f32, -1.24 + 0.31 * (k + 1) as f32); let c = if k % 2 == 0 { [0.82, 0.80, 0.74] } else if kind == 0 { red } else { [0.05, 0.20, 0.38] }; let p = |x: f32, z: f32, h: f32| Vec3::new(x, 2.36 - z * 0.16 + h, z); m.quad([p(a, -0.95, 0.05), p(b, -0.95, 0.05), p(b, 0.80, 0.05), p(a, 0.80, 0.05)], Vec3::new(0.0, 0.99, 0.16), 0, c, 1.0); m.quad([p(a, -0.95, 0.03), p(b, -0.95, 0.03), p(b, 0.80, 0.03), p(a, 0.80, 0.03)], Vec3::NEG_Y, 0, c.map(|v| v * 0.7), 1.0); m.quad([p(a, -0.95, 0.05), p(b, -0.95, 0.05), p(b, -0.95, -0.17), p(a, -0.95, -0.17)], Vec3::NEG_Z, 0, c, 1.0); } }
    let rose = |m: &mut Mesh, a: Vec3, l: f32, lean: Vec3, c: [f32; 3]| { let b = a + (Vec3::Y + lean).normalize() * l; let s = Vec3::new(0.004, 0.0, 0.0); let green = [0.04, 0.19, 0.04]; m.quad([a - s, a + s, b + s, b - s], Vec3::new(0.0, 0.3, -1.0), 0, green, 1.0); let leaf = a.lerp(b, 0.68); m.quad([leaf + Vec3::new(-0.05, 0.02, 0.0), leaf + Vec3::new(0.0, -0.012, -0.02), leaf + Vec3::new(0.05, 0.02, 0.0), leaf + Vec3::new(0.0, 0.012, 0.02)], Vec3::new(0.0, 0.8, -0.6), 0, green, 1.0);
        let o = m.v.len() as u32; let k = 0.036; for n in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Vec3::Y, -Vec3::Y] { m.v.push(V { pos: (b + n * k * if n.y == 0.0 { 1.0 } else { 1.15 }).to_array(), nm: nm(n.to_array(), 0), col: rgba(if n.y > 0.0 { c.map(|v| v * 0.55) } else { c }, 1.0), uv: 0 }); } for q in 0..4u32 { let e = (q + 1) % 4; m.i.extend([o + q, o + 4, o + e, o + q, o + e, o + 5]); } };
    let bucket = |m: &mut Mesh, x: f32, z: f32, y: f32, s: f32, count: usize| { let tin = [[0.35, 0.36, 0.37], [0.08, 0.22, 0.12], [0.75, 0.73, 0.68]][(r2() * 2.99) as usize]; for k in 0..8 { let (a, b) = (k as f32 / 8.0 * TAU, (k + 1) as f32 / 8.0 * TAU); let p = |g: f32, r: f32, h: f32| Vec3::new(x + g.cos() * r, y + h, z + g.sin() * r); let g = (a + b) / 2.0; m.quad([p(a, s * 0.75, 0.0), p(b, s * 0.75, 0.0), p(b, s, s * 2.1), p(a, s, s * 2.1)], Vec3::new(g.cos(), 0.0, g.sin()), 3, tin, 1.0); } let all = r2(); for k in 0..count { let (g, l) = (k as f32 * 2.399, s * 0.92 * ((k as f32 + 0.5) / count as f32).sqrt()); let c = if all < 0.12 { [0.80, 0.55, 0.05] } else if all < 0.2 { [0.80, 0.76, 0.68] } else { [0.42 + 0.22 * r2(), 0.008, 0.02] }; let (cx, cz) = (g.cos() * l, g.sin() * l); rose(m, Vec3::new(x + cx * 0.7, y + s * 1.2, z + cz * 0.7), 0.26 + s * 1.1 + 0.05 * r2(), Vec3::new(cx, 0.0, cz) * 1.7, c); } };
    match kind {
        0 => { for k in 0..5 { bucket(&mut m, -0.88 + 0.44 * k as f32, 0.12, 0.80, 0.125, 17); } for k in 0..4 { bucket(&mut m, -0.80 + 0.53 * k as f32, -0.20, 0.80, 0.085, 9); } for k in 0..3 { bucket(&mut m, -0.8 + 0.8 * k as f32, -0.70, 0.0, 0.16, 20); } }
        1 => { bucket(&mut m, -0.28, 0.02, 0.80, 0.135, 20); bucket(&mut m, 0.24, 0.04, 0.80, 0.11, 13); for k in 0..4 { rose(&mut m, Vec3::new(-0.45 + 0.28 * k as f32, 0.815, -0.24), 0.3, Vec3::new(9.0, 0.0, 0.0), red); } }
        _ => { // piles, books that stand with their backs to one, and a shelf behind
            for row in 0..3 { let z = -0.29 + 0.21 * row as f32; for k in 0..11 { let x = -0.99 + 0.198 * k as f32; let c = COVERS[(r2() * 7.99) as usize]; let tall = 1 + (r2() * (2.0 + 2.0 * row as f32)) as i32; for q in 0..tall { let c = if q + 1 == tall { c } else { COVERS[(r2() * 7.99) as usize] }; let y = 0.80 + 0.032 * q as f32; let e = (r2() - 0.5) * 0.02; m.block([x - 0.072 + e, y, z - 0.092], [x + 0.072 + e, y + 0.03, z + 0.092], 0, c, 1.0); if q + 1 == tall { m.block([x - 0.045 + e, y + 0.03, z - 0.02], [x + 0.045 + e, y + 0.0312, z + 0.045], 0, COVERS[(r2() * 7.99) as usize].map(|v| (v + 0.25).min(0.85)), 1.0); } } } }
            m.block([-1.05, 0.80, 0.30], [1.05, 0.83, 0.42], 0, [0.32, 0.18, 0.08], 1.0); let mut x = -1.02; while x < 1.0 { let t = 0.018 + 0.028 * r2(); let h = 0.18 + 0.07 * r2(); m.block([x, 0.83, 0.31], [x + t, 0.83 + h, 0.41], 0, COVERS[(r2() * 7.99) as usize], 1.0); x += t + 0.002; } bucket(&mut m, 0.95, -0.66, 0.0, 0.13, 14); }
    }
    (m.v, m.i)
}

/// The stalls about, as long as it is the day.
#[derive(Default)] pub struct Fest { pub stalls: Vec<Stall>, pub at: [f32; 2], pub t: f32, pub seen: usize, pub mesh: [usize; 3] }
impl Fest { pub fn block(&self, p: &mut [f32; 2], r: f32) -> bool { let mut hit = false; for s in &self.stalls { if let Some(q) = s.out(*p, r) { *p = q; hit = true; } } hit } }
/// Whether a stall can stand here: on the pavement, all of it, with room to walk in front.
fn fits(st: &Streets, s: &Stall) -> bool { let [w, d] = s.half(); [(-w, -d), (w, -d), (w, d), (-w, d), (0.0, -d - 1.0), (-w, -d - 0.7), (w, -d - 0.7), (0.0, d + 0.5)].iter().all(|&(x, z)| { let p = s.at(x, z); st.surface(p[0], p[1]) == 1 && st.well(p[0], p[1]).is_none() }) && { let mut p = [s.x, s.z]; st.resolve(&mut p, w.max(d) + 0.15).is_none() } }
impl Game {
    /// Keeps the stalls, whoever sells and buys at them, and the walkers who go round them.
    pub fn fair_day(&mut self, dt: f32) {
        if !self.folk.events.iter().any(|e| e.id == on::ROSES) { if !self.fest.stalls.is_empty() { self.fest.stalls.clear(); self.fest.seen = 0; } return; }
        self.fest.t -= dt; let at = self.at; let cells = self.cells.len(); let moved = (at[0] - self.fest.at[0]).hypot(at[1] - self.fest.at[1]);
        if self.fest.t < 0.0 && (moved > 25.0 || cells != self.fest.seen) || moved > 60.0 { self.fest.t = 0.7; self.fest.at = at; self.fest.seen = cells; self.fest.stalls = self.stalls(at); }
        for p in &mut self.folk.all { if p.v < 0.1 || p.on != crate::folk::On::Street || p.held || (p.x - at[0]).abs() > 90.0 || (p.z - at[1]).abs() > 90.0 { continue; } for s in &self.fest.stalls { if let Some(q) = s.out([p.x, p.z], 0.35) { let k = 1.0 - (-dt * 9.0).exp(); p.x += (q[0] - p.x) * k; p.z += (q[1] - p.z) * k; let f = s.at(0.0, -s.half()[1] - 0.5); let (dx, dz) = (f[0] - s.x, f[1] - s.z); let l = dx.hypot(dz).max(0.01); p.x += dx / l * dt * 1.5; p.z += dz / l * dt * 1.5; } } }
    }
    fn stalls(&self, c: [f32; 2]) -> Vec<Stall> {
        let (st, net) = (&self.streets, &self.streets.net); let far = 190.0; let mut out: Vec<Stall> = Vec::new(); let mut things: std::collections::HashMap<(i32, i32), Vec<[f32; 2]>> = Default::default(); let sq = |v: f32| (v / 4.0).floor() as i32;
        for q in self.cells.values().flat_map(|c| &c.puts) { let p = q.inst.pos; if (p[0] - c[0]).abs() < far + 9.0 && (p[2] - c[1]).abs() < far + 9.0 { things.entry((sq(p[0]), sq(p[2]))).or_default().push([p[0], p[2]]); } }
        let free = |s: &Stall, out: &[Stall]| fits(st, s) && !out.iter().any(|o| (o.x - s.x).hypot(o.z - s.z) < 4.5) && { let (a, b) = (sq(s.x), sq(s.z)); let h = s.half(); !(a - 1..=a + 1).flat_map(|i| (b - 1..=b + 1).map(move |j| (i, j))).filter_map(|k| things.get(&k)).flatten().any(|p| { let (dx, dz) = (p[0] - s.x, p[1] - s.z); let (q, w) = s.yaw.sin_cos(); (dx * w + dz * q).abs() < h[0] + 0.45 && (-dx * q + dz * w).abs() < h[1] + 0.45 }) };
        // the bookshops first: a table beside their door
        for (_, i) in self.folk.town.around(c[0], c[1], far) { let s = &self.folk.town.shops[i]; if s.kind != 9 { continue; } let Some(e) = net.nearest_in(s.at[0], s.at[1], 60.0, 2, 9) else { continue }; let door = self.folk.town.doors.get(&crate::folk::spot_of(s.at)).copied(); let key = 1 << 20 | i as u32; let (dx, dz) = (e.at.dx, e.at.dz); let side = ((s.at[0] - e.at.x) * -dz + (s.at[1] - e.at.z) * dx).signum(); let (nx, nz) = (-dz * side, dx * side); let house = nx.atan2(-nz); let mut l = Vec::new();
            if let Some(d) = door { for a in [2.2, -2.2, 3.4, -3.4, 5.0, -5.0] { for b in [0.0, -0.6, -1.2] { l.push(([d[0] + dx * a + nx * b, d[1] + dz * a + nz * b], house + PI)); } } }
            let w = net.w[e.e as usize] / 2.0; for a in [0.0, 2.5, -2.5, 5.0, -5.0, 8.0, -8.0] { for b in [0.75, 1.3, 2.0] { l.push(([e.at.x + dx * a + nx * (w + b), e.at.z + dz * a + nz * (w + b)], house)); } }
            if let Some(q) = l.into_iter().map(|(p, yaw)| Stall { x: p[0], z: p[1], yaw, kind: 2, key }).find(|q| free(q, &out)) { out.push(q); } }
        // then the kerbs of all streets, more of them where there are more shops
        let mut edges: Vec<u32> = Vec::new(); net.grid.near(c[0], c[1], far, |i| edges.push(net.segs[i as usize].e)); edges.sort_unstable(); edges.dedup();
        for e in edges { let k = e as usize; if net.rank[k] < 2 || net.len[k] < 30.0 { continue; } let w = net.w[k] / 2.0; let n = ((net.len[k] - 20.0) / 15.0) as i32; for q in 0..=n { let s = 10.0 + (net.len[k] - 20.0) * (q as f32 + 0.5) / (n + 1) as f32; let p = net.at(e, s); if (p.x - c[0]).hypot(p.z - c[1]) > far { continue; } let shops = self.folk.town.around(p.x, p.z, 45.0).count() as f32; let walks = st.surface(p.x, p.z) == 1; let often = if walks && w > 3.5 { 0.92 } else { (0.12 + shops / 40.0).min(0.66) };
            for side in [-1.0f32, 1.0] { let seed = (e as i32).wrapping_mul(131) + q * 2 + (side > 0.0) as i32; if hash(seed, 911) > often { continue; } let r = hash(seed, 912); let kind = if r < 0.30 { 0 } else if r < 0.80 { 1 } else { 2 }; let (nx, nz) = (-p.dz * side, p.dx * side); for o in if walks { [w - 0.8, w - 1.6, w - 2.6] } else { [w + 0.8, w + 1.3, w + 2.0] } { if walks && o < 1.8 { break; } let yaw = nx.atan2(-nz) + if walks { PI } else { 0.0 }; let s = Stall { x: p.x + nx * o, z: p.z + nz * o, yaw, kind, key: 1 << 24 | (seed as u32 & 0xffffff) }; if free(&s, &out) { out.push(s); break; } } } } }
        out
    }
    pub fn draw_fair(&self, view: &crate::render::View, crowd: &mut crate::render::Crowd, eye: Vec3) {
        for s in &self.fest.stalls { let p = Vec3::new(s.x, self.ground(s.x, s.z), s.z); let d = p - eye; let l = d.length(); if l > 185.0 { continue; } let i = Inst { pos: p.to_array(), yaw: s.yaw, sx: 1.0, sy: 1.0, tint: !0, phase: 0.5 }; let m = self.fest.mesh[s.kind as usize]; if view.ball(d + Vec3::Y, 2.0) { crowd.seen[0][m].push(i); } if l < 80.0 { crowd.seen[2][m].push(i); } }
    }
    /// What there is to buy here.
    pub fn stall_here(&self, x: f32, z: f32) -> Option<(f32, u8)> { self.fest.stalls.iter().map(|s| { let f = s.at(0.0, -s.half()[1] - 0.6); ((f[0] - x).hypot(f[1] - z), s.kind) }).filter(|q| q.0 < 1.5).min_by(|a, b| a.0.total_cmp(&b.0)) }
}
