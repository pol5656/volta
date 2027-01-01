// How people carry themselves on their way: they see each other coming and make room, turn a shoulder, climb stairs step by step, lean into a start and out of a stop, wait, and mind the weather.
// Only sums and bones here; what the game does with it is in manners.rs, act.rs and folk.rs.
use crate::body::{Joints, Pose, Rigs, B};
use crate::world::hash;
use glam::{Quat, Vec3};
use std::f32::consts::PI;

fn soft(a: f32, b: f32, v: f32) -> f32 { let k = ((v - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

// ---------- two who meet
/// Room between the middles of two people who pass each other.
pub const SPACE: f32 = 0.74;
/// Somebody on their way: where, which way they look, how fast.
#[derive(Clone, Copy)] pub struct Going { pub at: [f32; 2], pub yaw: f32, pub v: f32, /** how much wider than one person: two who walk side by side */ pub wide: f32 }
/// How somebody else is met. side: -1 they are on the left, 1 on the right; near: how close they pass, 0 to 1; aside: metres a second to go to the right.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Meet { pub side: f32, pub near: f32, pub aside: f32 }
/// What `a` does about `b`. Both come to answers that fit each other: each goes away from the side the other is on, and head on both keep to the right.
pub fn meet(a: Going, b: Going) -> Option<Meet> {
    let (dx, dz) = (b.at[0] - a.at[0], b.at[1] - a.at[1]); if dx.abs() > 5.0 || dz.abs() > 5.0 { return None; }
    let (hx, hz) = (a.yaw.sin(), -a.yaw.cos()); let (ahead, right) = (dx * hx + dz * hz, -dx * hz + dz * hx); let (wx, wz) = (b.yaw.sin() * b.v, -b.yaw.cos() * b.v); let (along, across) = (wx * hx + wz * hz, -wx * hz + wz * hx);
    let d = dx.hypot(dz); let moves = (wx - hx * a.v).hypot(wz - hz * a.v); let near = if moves > 0.35 { (1.0 - soft(0.55, 1.15, d)) * (1.0 - soft(0.55, 1.05, right.abs())) } else { 0.0 };
    let closing = a.v - along; let t = if closing > 0.05 { (ahead / closing).max(0.0) } else if ahead.abs() < 0.6 { 0.0 } else { f32::MAX }; let mut aside = 0.0; let mut side = if right < 0.0 { -1.0 } else { 1.0 };
    if a.v > 0.1 && t < 2.4 && ahead > -0.25 { let at = right + across * t; if at.abs() < 0.05 { side = -1.0; } else { side = at.signum(); } let need = SPACE + a.wide + b.wide - at.abs(); if need > 0.0 { aside = -side * need * 2.6 * (1.0 - soft(1.5, 2.4, t)); } }
    (near > 0.01 || aside != 0.0).then_some(Meet { side, near, aside })
}

// ---------- the turn of the shoulders
/// Turns the upper body for whoever passes at that side: the shoulder on their side goes back, the arm comes in, the weight goes to the other foot. way: 1 turns towards them, -1 away.
pub fn give_way(p: &mut Pose, side: f32, near: f32, way: f32) {
    let k = near.clamp(0.0, 1.0); let a = side * way * k; p.bend(1, 0.0, -a * 0.20, side * k * 0.05); p.bend(2, 0.0, -a * 0.26, side * k * 0.04); p.bend(CHEST, 0.0, -a * 0.26, 0.0); p.bend(NECK, 0.0, a * 0.32, -side * k * 0.04); p.bend(HEAD, 0.0, a * 0.26, 0.0);
    let (arm, fore, other) = if side < 0.0 { (ARM_L, FORE_L, ARM_R) } else { (ARM_R, FORE_R, ARM_L) }; p.bend(arm, 0.30 * k, 0.0, -side * 0.06 * k); p.bend(fore, 0.95 * k, side * 0.55 * k, 0.0); p.bend(other, -0.10 * k, 0.0, 0.0); p.hip.x -= side * k * 0.03;
}
const CHEST: usize = 3; const NECK: usize = 4; const HEAD: usize = 5; const ARM_L: usize = 7; const FORE_L: usize = 8; const ARM_R: usize = 11; const FORE_R: usize = 12; const THIGH_L: usize = 14; const SHIN_L: usize = 15; const FOOT_L: usize = 16; const THIGH_R: usize = 18;

/// The body as a whole. pitch: leans forward; reel: thrown off balance, to the front and to the right; pant: out of breath.
pub fn weight(p: &mut Pose, pitch: f32, reel: [f32; 2], pant: f32, t: f32) {
    if pitch.abs() > 0.003 { p.bend(1, -pitch * 0.45, 0.0, 0.0); p.bend(2, -pitch * 0.35, 0.0, 0.0); p.bend(CHEST, -pitch * 0.2, 0.0, 0.0); p.bend(NECK, pitch * 0.35, 0.0, 0.0); p.bend(HEAD, pitch * 0.35, 0.0, 0.0); }
    let r = reel[0].abs().max(reel[1].abs()); if r > 0.004 { p.bend(1, -reel[0] * 0.40, 0.0, -reel[1] * 0.34); p.bend(CHEST, -reel[0] * 0.18, 0.0, -reel[1] * 0.16); p.bend(HEAD, reel[0] * 0.25, 0.0, reel[1] * 0.20); p.bend(ARM_L, 0.35 * r, 0.0, -0.85 * r); p.bend(ARM_R, 0.35 * r, 0.0, 0.85 * r); p.bend(FORE_L, 0.7 * r, 0.0, 0.0); p.bend(FORE_R, 0.7 * r, 0.0, 0.0); }
    if pant > 0.02 { let b = (t * 8.4).sin(); p.bend(2, (0.035 * b - 0.05) * pant, 0.0, 0.0); p.bend(CHEST, 0.045 * b * pant, 0.0, 0.0); for (c, s) in [(6, -1.0f32), (10, 1.0)] { p.bend(c, 0.0, 0.0, s * 0.05 * (b + 1.0) * pant); } p.bend(HEAD, -0.04 * b * pant, 0.0, 0.0); }
}

// ---------- what they do with themselves
/// Movements of the trunk and the head that go with a habit; the hands follow in hands().
pub fn habit(p: &mut Pose, g: &str, k: f32, t: f32) {
    match g {
        "watch" => { p.bend(NECK, -0.22 * k, 0.12 * k, 0.0); p.bend(HEAD, -0.25 * k, 0.12 * k, 0.0); }
        "peek" => { let s = (t * 0.9).sin(); let s = s.signum() * s.abs().sqrt(); p.bend(1, -0.16 * k, -0.10 * s * k, 0.0); p.bend(CHEST, 0.0, -0.18 * s * k, 0.0); p.bend(NECK, 0.05 * k, -0.35 * s * k, 0.0); p.bend(HEAD, 0.08 * k, -0.45 * s * k, 0.0); p.hip.z -= 0.03 * k; }
        "yawn" => { let o = (t * 1.3).sin() * 0.5 + 0.5; p.bend(CHEST, 0.10 * o * k, 0.0, 0.0); p.bend(HEAD, 0.24 * o * k, 0.0, 0.05 * k); }
        "scratch" => p.bend(HEAD, -0.12 * k, 0.10 * k, 0.12 * k),
        "sway" => { let s = (t * 0.8).sin() * k; p.hip.x += 0.045 * s; p.q[0] = Quat::from_rotation_z(-0.05 * s) * p.q[0]; p.bend(1, 0.0, 0.0, 0.07 * s); p.bend(THIGH_L, 0.0, 0.0, 0.05 * s); p.bend(THIGH_R, 0.0, 0.0, 0.05 * s); p.bend(HEAD, 0.0, 0.18 * (t * 0.37).sin() * k, 0.0); }
        "cover" => { p.bend(1, -0.12 * k, 0.0, 0.0); p.bend(CHEST, -0.16 * k, 0.0, 0.0); p.bend(HEAD, -0.18 * k, 0.0, 0.0); }
        "huddle" => { p.bend(CHEST, -0.18 * k, 0.0, 0.0); p.bend(6, 0.0, 0.0, -0.10 * k); p.bend(10, 0.0, 0.0, 0.10 * k); p.bend(NECK, -0.10 * k, 0.0, 0.0); p.bend(HEAD, -0.12 * k, 0.0, 0.0); }
        "wipe" => p.bend(HEAD, -0.10 * k, 0.12 * (t * 2.2).sin() * k, 0.0),
        "fan" => p.bend(HEAD, 0.10 * k, 0.0, 0.0),
        "duck" => { p.bend(1, -0.34 * k, 0.0, 0.0); p.bend(CHEST, -0.26 * k, 0.10 * k, 0.0); p.bend(NECK, -0.20 * k, 0.0, 0.0); p.bend(HEAD, -0.15 * k, 0.15 * k, 0.0); p.hip.y -= 0.10 * k; }
        "shoo" => { let s = (t * 11.0).sin(); p.bend(1, 0.08 * k, 0.0, 0.05 * s * k); p.bend(CHEST, 0.06 * k, 0.10 * s * k, 0.0); p.bend(HEAD, -0.10 * k, -0.22 * k, 0.10 * k); }
        "thanks" => { let n = (t * 5.0).sin().max(0.0) * k; p.bend(NECK, -0.14 * n, 0.0, 0.0); p.bend(HEAD, -0.20 * n, 0.0, 0.0); }
        "winded" => { p.squat(0.24 * k, 0.8); p.bend(1, -0.42 * k, 0.0, 0.0); p.bend(CHEST, -0.18 * k, 0.0, 0.0); p.bend(HEAD, 0.30 * k, 0.0, 0.0); }
        _ => {}
    }
}
/// Where the hands go for the habits of this file.
pub fn hands(rigs: &Rigs, who: usize, g: &str, k: f32, t: f32, yaw: f32, j: &mut Joints) {
    let r = Quat::from_rotation_y(-yaw); let h = rigs.rigs[who].h / 1.75; let w = |x: f32, y: f32, z: f32| r * Vec3::new(x, y, z) * h; let (chest, head) = (j.p[CHEST], j.p[HEAD]); let knee = [j.p[SHIN_L], j.p[SHIN_L + 4]]; let mut to = |s: f32, p: Vec3| rigs.reach(who, j, s, p, k, yaw);
    match g {
        "watch" => to(-1.0, chest + w(-0.03, -0.04, -0.33)), "yawn" => to(1.0, head + w(0.03, 0.0, -0.17)), "scratch" => to(1.0, head + w(0.10, 0.13 + 0.015 * (t * 11.0).sin(), 0.06)),
        "cover" => for s in [-1.0f32, 1.0] { to(s, head + w(0.10 * s, 0.22, -0.13)); }, "huddle" => for s in [-1.0f32, 1.0] { to(s, chest + w(-0.03 * s, -0.10 - 0.04 * s, -0.25)); },
        "wipe" => to(1.0, head + w(0.08 * (t * 2.2).sin(), 0.13, -0.15)), "fan" => to(1.0, head + w(0.13 + 0.05 * (t * 13.0).sin(), -0.06, -0.25)),
        "thanks" => to(1.0, chest + w(0.24, 0.20, -0.28)), "hi" => to(1.0, head + w(0.26 + 0.05 * (t * 10.0).sin(), 0.06, -0.20)),
        "duck" => { to(1.0, head + w(0.10, 0.10, 0.05)); to(-1.0, head + w(-0.08, 0.12, -0.03)); }
        "shoo" => { to(1.0, head + w(0.20 * (t * 11.0).sin() + 0.12, 0.34, -0.26)); to(-1.0, head + w(-0.06, 0.02, -0.24)); }
        "strap" => to(1.0, head + w(0.16, 0.36, -0.12)),
        "winded" => { to(-1.0, knee[0] + w(-0.02, 0.10, -0.05)); to(1.0, knee[1] + w(0.02, 0.10, -0.05)); }
        _ => {}
    }
}
/// What somebody who waits in the street does now. Everybody has turns of their own length, so that a queue never moves as one.
pub fn waiting(id: i32, t: f32) -> Option<&'static str> {
    let h = hash(id, 73); let turn = 4.5 + 4.5 * h; let n = t / turn + h * 31.0; let q = hash(id, 200 + n.floor() as i32 % 5000); let short = n.fract() * turn < 2.6;
    if q < 0.14 { short.then_some("watch").or(Some("sway")) } else if q < 0.30 { Some("peek") } else if q < 0.37 { short.then_some("yawn") } else if q < 0.44 { short.then_some("scratch") } else if q < 0.62 { Some("sway") } else if q < 0.74 { Some("phone") } else if q < 0.82 { Some("folded") } else if q < 0.90 { Some("pocket") } else { None }
}
/// In the rain, for those without an umbrella: 0 nothing against it, 1 huddled up, 2 the hands over the head, 3 huddled up.
pub fn against_rain(id: i32) -> u8 { let h = hash(id, 74); if h < 0.46 { 1 } else if h < 0.66 { 2 } else if h < 0.90 { 3 } else { 0 } }

// ---------- the length of a step
/// Metres that one turn of the walk covers. The clip of the walk is made at the speed that suits each of them, so its feet stay where they stand only at that length.
pub fn stride(v: f32, own: f32, h: f32) -> f32 { let v = v.abs(); let walk = 1.36 * (own.clamp(0.4, 1.6) / 1.32).sqrt(); let run = 0.62 + 0.62 * v; (walk + (run - walk).max(0.0) * soft(1.9, 2.5, v)) * h / 1.75 }

// ---------- stairs
/// What the feet remember from one picture to the next: how high the ground under each is, how far the hips had to sink, and whether these are stairs.
#[derive(Clone, Copy, Default)] pub struct Steps { feet: [f32; 2], sink: f32, pub on: f32, set: bool }
/// How deep a step is, front to back.
pub const TREAD: f32 = 0.30;
/// Metres that one turn of the walk covers on stairs: one step a foot, or two at a time for whoever hurries.
pub fn stairs_stride(v: f32) -> f32 { TREAD * 2.0 * (1.0 + soft(1.25, 1.9, v.abs())) }
/// The ground a body goes by, without the edges of the steps, and how steeply it goes up ahead.
pub fn slope(x: f32, z: f32, yaw: f32, floor: &dyn Fn(f32, f32) -> f32) -> (f32, f32) {
    let (hx, hz) = (yaw.sin(), -yaw.cos()); let l: [f32; 7] = std::array::from_fn(|k| { let q = (k as f32 - 3.0) * 0.1; floor(x + hx * q, z + hz * q) }); (l.iter().sum::<f32>() / 7.0, (l[5] + l[6] - l[0] - l[1]) / 1.0)
}
/// Puts both feet on the ground that is under them. j stands at `at`, whose height is that of slope(); stride: what one turn of the walk covers on the flat; v: how fast they go.
pub fn tread(rigs: &Rigs, who: usize, j: &mut Joints, at: Vec3, yaw: f32, v: f32, stride: f32, s: &mut Steps, dt: f32, floor: &dyn Fn(f32, f32) -> f32) {
    let (_, steep) = slope(at.x, at.z, yaw, floor); let f = Vec3::new(yaw.sin(), 0.0, -yaw.cos()); let rest = rigs.rest(who); let sole = rest[FOOT_L].y; let set = s.set; let k = |r: f32| if set { 1.0 - (-dt * r).exp() } else { 1.0 };
    let stairs = (steep.abs() > 0.30 && steep.abs() < 1.2) as i32 as f32; let (fast, slow) = (k(22.0), k(7.0)); s.on += (stairs - s.on) * slow; let short = 1.0 + (stairs_stride(v) / stride.max(0.3) - 1.0).min(0.0) * s.on;
    // where each ankle goes: shorter steps on stairs, and up to the height of what is under the foot
    let mut goal = [Vec3::ZERO; 2]; let mut flat = true; for (n, foot) in [FOOT_L, FOOT_L + 4].into_iter().enumerate() {
        let mut p = j.p[foot]; let ahead = (p - at).dot(f); p += f * ahead * (short - 1.0); let lift = (p.y - at.y - sole).max(0.0); let swings = soft(0.02, 0.09, lift); let u = |q: f32| floor(p.x + f.x * q, p.z + f.z * q); let mut y = u(0.0).max(u(0.10)); if swings > 0.0 { y += (y.max(u(0.20)).max(u(-0.10)) - y) * swings; }
        // nothing further away than a leg reaches counts: a wall, or the edge of a roof
        if (y - at.y).abs() > 0.55 { y = at.y; } let y = y - at.y; s.feet[n] += (y - s.feet[n]) * fast; if s.feet[n].abs() > 0.012 { flat = false; } p.y += s.feet[n] + lift * s.on * 0.35; goal[n] = p;
    }
    s.set = true; if flat && s.on < 0.02 && s.sink.abs() < 0.004 { s.sink = 0.0; return; }
    // the hips sink until both legs reach
    let (l1, l2) = (rest[THIGH_L].distance(rest[SHIN_L]), rest[SHIN_L].distance(rest[FOOT_L])); let long = (l1 + l2) * 0.996; let mut sink = 0.0f32; for (n, thigh) in [THIGH_L, THIGH_R].into_iter().enumerate() { let h = j.p[thigh]; let side = (h - goal[n]).with_y(0.0).length(); let most = goal[n].y + (long * long - side * side).max(0.04).sqrt(); sink = sink.max(h.y - most); } s.sink += (sink.min(0.45) - s.sink) * k(16.0).max(if sink > s.sink { 0.5 } else { 0.0 }); for p in &mut j.p { p.y -= s.sink; }
    for (n, a) in [THIGH_L, THIGH_R].into_iter().enumerate() { let (b, c) = (a + 1, a + 2); let was = j.p[c]; let out = (j.p[b] - (j.p[a] + j.p[c]) * 0.5).normalize_or(f) * 0.5 + f; let (e, h) = crate::body::bend(j.p[a], goal[n], l1, l2, out); j.q[a] = crate::body::arc(j.q[a], e - j.p[a], rest[b] - rest[a]); j.p[b] = e; j.q[b] = crate::body::arc(j.q[b], h - e, rest[c] - rest[b]); j.p[c] = h; j.p[c + 1] += h - was; }
}
/// How much the trunk leans for the stairs: forward on the way up, a little back on the way down.
pub fn climb_lean(steep: f32) -> f32 { if steep > 0.0 { steep.min(0.7) * 0.34 } else { steep.max(-0.7) * 0.10 } }
const _: () = assert!(B == 26);
/// How far a body turns while it stands, as a walk on the spot: the share of a step, and how quickly the feet go.
pub fn shuffle(turn: f32) -> f32 { soft(0.7, 3.2, turn.abs()) * 0.55 }
/// Sitting down and getting up, k from 0 (stands) to 1 (sits): how far the body is on its way, and how much the trunk goes forward for it.
pub fn sitting(k: f32) -> (f32, f32) { (soft(0.0, 1.0, k), (k.clamp(0.0, 1.0) * PI).sin() * 0.55) }
/// Off balance: a blow swings back and dies away.
#[derive(Clone, Copy, Default)] pub struct Reel { pub x: [f32; 2], v: [f32; 2] }
impl Reel {
    /// ahead, right: which way the body goes.
    pub fn kick(&mut self, ahead: f32, right: f32) { self.v[0] += ahead * 7.0; self.v[1] += right * 7.0; }
    pub fn step(&mut self, dt: f32) { for k in 0..2 { self.v[k] += (-self.x[k] * 46.0 - self.v[k] * 6.5) * dt; self.x[k] = (self.x[k] + self.v[k] * dt).clamp(-0.8, 0.8); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Two people walk towards the same spot, each by their own rule, and neither knows what the other will do.
    fn cross(mut a: Going, mut b: Going) -> (f32, [f32; 2]) {
        let dt = 1.0 / 60.0; let mut least = f32::MAX; let (mut va, mut vb) = (0.0f32, 0.0f32); let mut off = [0.0f32; 2];
        for _ in 0..600 { let (m, n) = (meet(a, b), meet(b, a)); let [o0, o1] = &mut off; for (p, v, m, o) in [(&mut a, &mut va, m, o0), (&mut b, &mut vb, n, o1)] { *v += (m.map_or(0.0, |m| m.aside.clamp(-0.7, 0.7)) - *v) * 0.2; *o += *v * dt; let (s, c) = p.yaw.sin_cos(); p.at[0] += (s * p.v + c * *v) * dt; p.at[1] += (-c * p.v + s * *v) * dt; } least = least.min((a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1])); } (least, off)
    }
    /// Nobody walks through anybody, whatever the angle, and nobody is sent far off their way for it.
    #[test] fn people_make_room() {
        let mut bad = Vec::new(); for deg in [180.0f32, 170.0, 150.0, 120.0, 90.0, 0.0] { for off in [-0.5f32, -0.2, -0.02, 0.0, 0.02, 0.2, 0.5] { for (v, w) in [(1.3, 1.3), (1.6, 0.9), (1.2, 0.0)] {
            if deg == 0.0 && v <= w { continue; } let yaw = deg.to_radians(); let b = Going { at: [off - yaw.sin() * w * 4.0, -4.0 * v + yaw.cos() * w * 4.0], yaw, v: w, wide: 0.0 }; let (d, o) = cross(Going { at: [0.0, 0.0], yaw: 0.0, v, wide: 0.0 }, b); if d < 0.45 || o.iter().any(|o| o.abs() > 1.3) { bad.push(format!("{deg}° {off} {v}/{w}: {d:.2} m apart, aside {o:.2?}")); }
        } } } assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
/// The telephone in the hand of whoever looks at one or talks into one.
pub fn telephone(g: &str, j: &Joints, yaw: f32, id: u32, d: &mut crate::fest::Draw) {
    let call = match g { "phone" | "sitphone" => false, "call" | "sitcall" => true, _ => return }; let f = Vec3::new(yaw.sin(), 0.0, -yaw.cos()); let (r, l) = (crate::fest::hold(j, 1.0), crate::fest::hold(j, -1.0)); let hand = if l.y > r.y + 0.05 { l } else { r }; let head = j.p[5] + Vec3::Y * 0.07;
    let (z, up) = if call { let z = (head - hand).with_y(0.0).normalize_or(f); (z, (Vec3::Y - f * 0.45).normalize()) } else { ((head + f * 0.08 - hand).normalize_or(-f), Vec3::Y) }; let up = (up - z * up.dot(z)).normalize_or(f); let q = Quat::from_mat3(&glam::Mat3::from_cols(up.cross(z), up, z)); let c = hand + up * if call { 0.005 } else { 0.03 } + z * if call { 0.012 } else { 0.022 };
    let k = crate::world::hash(id as i32, 81); let case = [[0.02, 0.02, 0.024], [0.55, 0.05, 0.08], [0.05, 0.13, 0.34], [0.72, 0.70, 0.66], [0.62, 0.30, 0.42]][(k * 5.0) as usize % 5]; d.block(c, q, [0.037, 0.075, 0.0045], 0, case); let lit = crate::world::hash(id as i32, 82); d.block(c + z * 0.0048, q, [0.033, 0.070, 0.0006], 6, [[0.30, 0.42, 0.60], [0.62, 0.64, 0.66], [0.20, 0.45, 0.36]][(lit * 3.0) as usize % 3].map(|v: f32| if call { v * 0.12 } else { v * 0.8 }));
}
