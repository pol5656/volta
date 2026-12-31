// The cypress maze of Horta, planted in the 1790s: in at the upper gate, for the lower one leads nowhere, and Eros stands in the middle. The hedges are those of its model (src/models/laberint_horta.js), counted out again here, so that one can walk between them.
use super::*;

/// Outside the upper gate. Then: how far the maze is turned, half its breadth and depth, the breadth of a path, and how many rings of hedge there are.
pub const GATE: [f32; 2] = [-2013.6, -5936.2]; const TURN: f32 = -0.524; const HX: f32 = 19.5; const HZ: f32 = 23.0; const PATH: f32 = 2.05; const RINGS: i32 = 8;
const THICK: f32 = 0.375; const BODY: f32 = 0.22; const CELL: f32 = 0.1; const NX: i32 = 215; const NZ: i32 = 250;

/// Every piece of hedge: from x, z to x, z, in the maze's own measure.
fn hedges() -> Vec<[f32; 4]> {
    let mut l = Vec::new(); for r in 0..RINGS { let (x, z) = (HX - r as f32 * PATH, HZ - r as f32 * PATH * 1.06);
        for (q, [a, b, d, e]) in [[-x, -z, x, -z], [x, -z, x, z], [x, z, -x, z], [-x, z, -x, -z]].into_iter().enumerate() { let q = q as i32; let long = (d - a).hypot(e - b); let g = if r == 0 { if q % 2 == 0 { 0.5 } else { -1.0 } } else if hash(r * 7 + q, 5) > 0.3 { 0.14 + hash(r, q) * 0.72 } else { -1.0 }; let w = 1.35 / long; let on = |t: f32| [a + (d - a) * t, b + (e - b) * t]; if g < 0.0 { l.push([a, b, d, e]); } else { let (m, n) = (on(g - w / 2.0), on(g + w / 2.0)); l.push([a, b, m[0], m[1]]); l.push([n[0], n[1], d, e]); }
            if r < RINGS - 1 && hash(r + 3, q + 9) > 0.25 { let [u, v] = on(0.1 + hash(r + 1, q + 4) * 0.8); let s = |v: f32| if v < 0.0 { 1.0 } else { -1.0 }; let (p, o) = if q % 2 == 1 { (s(u) * PATH, 0.0) } else { (0.0, s(v) * PATH * 1.06) }; l.push([u, v, u + p, v + o]); } } } l
}
/// One step for every square of the plan from the middle outwards, so that the way in can be found from anywhere: Ariadne's thread.
fn thread(l: &[[f32; 4]]) -> Vec<u16> {
    let n = ((NX * 2 + 1) * (NZ * 2 + 1)) as usize; let mut m = vec![u16::MAX; n]; let at = |i: i32, j: i32| ((j + NZ) * (NX * 2 + 1) + i + NX) as usize; let free: Vec<bool> = (0..n as i32).map(|k| { let (i, j) = (k % (NX * 2 + 1) - NX, k / (NX * 2 + 1) - NZ); let p = [i as f32 * CELL, j as f32 * CELL]; p[0].abs() < HX && p[1] < HZ && l.iter().all(|h| crate::world::seg_dist(p[0], p[1], [h[0], h[1]], [h[2], h[3]]).0 > THICK + BODY + 0.005) }).collect();
    let mut q = std::collections::VecDeque::from([(0, 0)]); m[at(0, 0)] = 0; while let Some((i, j)) = q.pop_front() { let k = m[at(i, j)]; for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (a, b) = (i + a, j + b); if a.abs() > NX || b.abs() > NZ || !free[at(a, b)] || m[at(a, b)] != u16::MAX { continue; } m[at(a, b)] = k + 1; q.push_back((a, b)); } } m
}

/// p: where the player is, in the maze's measure. help: how long the thread still shows, and how often it was asked for.
pub struct Maze { mid: Vec3, l: Vec<[f32; 4]>, way: Vec<u16>, p: [f32; 2], t: f32, help: (f32, u32), end: f32 }
fn world(mid: Vec3, p: [f32; 2]) -> Vec3 { let (s, c) = TURN.sin_cos(); let (x, z) = (p[0] * c + p[1] * s, -p[0] * s + p[1] * c); mid + Vec3::new(x, 1.05 - 0.0975 * x - 0.0593 * z, z) }
impl Maze {
    pub fn new(g: &mut Game) -> Maze { let mid = g.marks.iter().find(|m| m.id == "laberint_horta").map_or(Vec3::new(-2027.29, 182.9, -5912.55), |m| Vec3::from(m.at)); let l = hedges(); let way = thread(&l); g.me.yaw = std::f32::consts::PI - TURN; g.say(t!("The maze"), t!("Eros waits in the middle. Space shows the way of Ariadne’s thread for a moment, and costs points. The real hedges are being replanted until 2027; these are as they were."), 9.0); Maze { mid, l, way, p: [0.0, -HZ - 1.6], t: 0.0, help: (0.0, 0), end: 0.0 } }
    fn steps(&self, p: [f32; 2]) -> u16 { let (i, j) = ((p[0] / CELL).round() as i32, (p[1] / CELL).round() as i32); if i.abs() > NX || j.abs() > NZ { return u16::MAX; } self.way[((j + NZ) * (NX * 2 + 1) + i + NX) as usize] }
    /// A place a little further along the thread.
    fn next(&self, far: usize) -> [f32; 2] { let (mut i, mut j) = ((self.p[0] / CELL).round() as i32, (self.p[1] / CELL).round() as i32); if self.steps(self.p) == u16::MAX { for r in 1..9 { if let Some(q) = (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))).filter(|q| self.steps([(i + q.0) as f32 * CELL, (j + q.1) as f32 * CELL]) < u16::MAX).min_by_key(|q| q.0 * q.0 + q.1 * q.1) { (i, j) = (i + q.0, j + q.1); break; } } } for _ in 0..far { let k = |a: i32, b: i32| self.steps([a as f32 * CELL, b as f32 * CELL]); if let Some(q) = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(|q| (i + q.0, j + q.1)).min_by_key(|q| k(q.0, q.1)).filter(|q| k(q.0, q.1) < k(i, j)) { (i, j) = q; } } [i as f32 * CELL, j as f32 * CELL] }
}
impl Pastime for Maze {
    fn step(&mut self, g: &mut Game, dt: f32, i: &Input) -> bool {
        self.help.0 -= dt; if self.end > 0.0 { self.end += dt; } else { self.t += dt; } let m = if self.end > 0.0 { [0.0; 2] } else { g.stride(dt, i) }; let (s, c) = TURN.sin_cos(); self.p[0] += m[0] * c - m[1] * s; self.p[1] += m[0] * s + m[1] * c; for _ in 0..3 { for h in &self.l { let (d, nx, nz) = crate::world::seg_dist(self.p[0], self.p[1], [h[0], h[1]], [h[2], h[3]]); let r = THICK + BODY; if d < r { self.p[0] += nx * (r - d); self.p[1] += nz * (r - d); } } } self.p[0] = self.p[0].clamp(-HX - 1.9, HX + 1.9); self.p[1] = self.p[1].clamp(-HZ - 1.9, HZ + 1.9);
        // the foot of the statue
        let l = self.p[0].hypot(self.p[1]); if l < 1.3 { let k = 1.3 / l.max(0.01); self.p = self.p.map(|v| v * k); } let q = world(self.mid, self.p); (g.me.x, g.me.z) = (q.x, q.z); g.me.h = q.y - g.floor(q.x, q.z); let yaw = g.me.yaw + g.look; let bob = (g.me.phase * 12.566).sin() * 0.018 * (g.me.v.abs() / 1.7).min(1.6); g.fov = damp(g.fov, 66.0, 4.0, dt); g.cam = Camera { pos: q + Vec3::Y * (1.62 + bob), yaw, pitch: g.bike.cam_pitch, roll: 0.0, fov: g.fov };
        if l < 2.9 && self.end == 0.0 { self.end = 0.01; g.hear("found", 0.8); } if self.end > 1.8 { let pts = (170u32.saturating_sub(self.t as u32 / 2)).max(50).saturating_sub(self.help.1 * 15).max(20); g.finish(true, pts, t!("Eros"), t!("{0}. Thread asked for: {1}. {2} points.", mmss(self.t), self.help.1, pts)); return true; } false
    }
    fn key(&mut self, g: &mut Game, c: KeyCode) { if c == KeyCode::Space && self.help.0 <= 0.0 && self.end == 0.0 { self.help = (4.0, self.help.1 + 1); g.hear("ding", 0.4); } }
    fn draw(&self, _g: &Game, d: &mut Draw) { if self.help.0 > 0.0 { let mut last = world(self.mid, self.p) + Vec3::Y * 0.3; for k in 1..14 { let q = world(self.mid, self.next(k * 9)) + Vec3::Y * 0.3; if q.distance(last) > 0.05 { d.tube(last, q, 0.02, 0.02, 25, [1.0, 0.25, 0.10]); } last = q; } } }
    fn inside(&self) -> bool { true }
    fn plan(&self) -> bool { false }
    fn write(&self, _g: &Game, p: &mut Pen, w: f32, _h: f32, u: f32) { head(p, w, u, &mmss(self.t), &t!("Eros is {} m from here, as the pigeon flies", self.p[0].hypot(self.p[1]) as u32)); }
    fn keys(&self) -> Vec<(&'static str, String)> { vec![("WASD", t!("walk")), ("Mouse", t!("look round")), ("Space", t!("Ariadne’s thread"))] }
    fn bot(&self, g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>) { let n = self.next(6); let (s, c) = TURN.sin_cos(); let (a, b) = (n[0] - self.p[0], n[1] - self.p[1]); let (x, z) = (a * c + b * s, -a * s + b * c); let e = bike::angle_to(g.me.yaw + g.look, x.atan2(-z)); let (f, r) = (e.cos(), e.sin()); use KeyCode::*; let mut l = Vec::new(); if f > 0.38 { l.push(KeyW); } if f < -0.38 { l.push(KeyS); } if r > 0.38 { l.push(KeyD); } if r < -0.38 { l.push(KeyA); } (l, vec![]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A maze nobody can walk through is a wall: the hedges are drawn elsewhere, and only this says that there is a way.
    #[test] fn there_is_a_way() { let l = hedges(); assert_eq!(l.len(), 73); let w = thread(&l); let at = |i: i32, j: i32| w[((j + NZ) * (NX * 2 + 1) + i + NX) as usize]; let gate = at(0, -((HZ + 1.6) / CELL) as i32); assert!(gate > 600 && gate < u16::MAX); }
}
