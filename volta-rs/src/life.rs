// Who else is about: cars, motorbikes and cyclists that keep right, follow each other and stop at red; people on the pavements. After src/traffic.js.
use crate::models::{hex, rgba};
use crate::world::{hash, light_state, Net, Streets};
use std::collections::HashMap;

pub struct Kind { pub id: &'static str, share: f32, pub len: f32, half: f32, slow: f32, white: bool }
pub const KINDS: [Kind; 11] = [k("taxi_bcn", 20., 4.65, 0.92, 99., true), k("moto_scooter", 16., 1.9, 0.42, 9., false), k("cyclist", 9., 1.8, 0.4, 5., false), k("van_white_bcn", 6., 4.4, 0.95, 99., true), k("car_hatch", 9., 4.15, 0.9, 99., false), k("car_saloon", 5., 4.7, 0.93, 99., false), k("car_suv", 7., 4.5, 0.94, 99., false), k("car_small", 8., 3.85, 0.88, 99., false), k("car_electric", 4., 4.7, 0.94, 99., false), k("tmb_bus", 3., 12., 1.27, 8., true), k("white_van", 5., 5.55, 1.02, 99., true)];
const fn k(id: &'static str, share: f32, len: f32, half: f32, slow: f32, white: bool) -> Kind { Kind { id, share, len, half, slow, white } }

pub struct Car { pub kind: usize, e: u32, way: f32, s: f32, lane: f32, pub v: f32, pub x: f32, pub z: f32, pub yaw: f32, pub tint: u32, next: Option<(u32, f32)>, pub roll: f32, wait: f32, temper: f32 }
pub struct Ped { pub who: usize, e: u32, way: f32, side: f32, off: f32, s: f32, pub x: f32, pub z: f32, pub yaw: f32, pub phase: f32, speed: f32, pub stand: f32 }
pub struct Life { pub cars: Vec<Car>, pub peds: Vec<Ped>, seed: i32, who: Vec<f32>, wish: [usize; 2] }

impl Life {
    pub fn new(who: Vec<f32>) -> Life { Life { cars: Vec::new(), peds: Vec::new(), seed: 1, who, wish: [90, 170] } }
    fn r(&mut self) -> f32 { self.seed = self.seed.wrapping_add(1); hash(self.seed, 77) }
    /// Moves everybody on by dt. (x, z) and (fx, fz): the rider and the way they ride. Answers with what the rider ran into.
    pub fn update(&mut self, dt: f32, t: f64, st: &Streets, x: f32, z: f32, fx: f32, fz: f32) {
        let n = st.net.clone();
        self.cars.retain(|c| (c.x - x).hypot(c.z - z) < 430.0 && c.wait < 60.0); self.peds.retain(|c| (c.x - x).hypot(c.z - z) < 150.0);
        let first = self.cars.is_empty(); for _ in 0..if first { 400 } else { 3 } { if self.cars.len() < self.wish[0] { self.bring_car(&n, x, z, if first { 25.0 } else { 190.0 }); } }
        let first = self.peds.is_empty(); for _ in 0..if first { 600 } else { 4 } { if self.peds.len() < self.wish[1] && !self.who.is_empty() { self.bring_ped(&n, st, x, z, if first { 6.0 } else { 75.0 }); } }
        // who drives where: the queue on every side of every street
        let mut rows: HashMap<(u32, bool, i32), Vec<(f32, f32, f32)>> = HashMap::new(); for c in &self.cars { rows.entry((c.e, c.way > 0.0, (c.lane * 2.0) as i32)).or_default().push((c.s, c.v, KINDS[c.kind].len)); }
        for c in &mut self.cars {
            let kind = &KINDS[c.kind]; let e = c.e as usize; let l = n.len[e]; let left = if c.way > 0.0 { l - c.s } else { c.s }; let mut want = (n.speed[e] * c.temper).min(kind.slow).min(14.0); let mut gap = f32::MAX;
            if c.next.is_none() { c.next = choose(&n, c.e, c.way, hash(c.e as i32, c.s as i32 + c.kind as i32)); }
            if let Some(q) = rows.get(&(c.e, c.way > 0.0, (c.lane * 2.0) as i32)) { for (s, v, len) in q { let d = (s - c.s) * c.way; if d > 0.01 { gap = gap.min(d - (len + kind.len) / 2.0 + v * 0.3); } } }
            if let Some((f, way)) = c.next { if left < 26.0 { for ((e2, w2, _), q) in &rows { if *e2 == f && *w2 == (way > 0.0) { for (s, _, len) in q { let d = left + if way > 0.0 { *s } else { n.len[f as usize] - s }; gap = gap.min(d - (len + kind.len) / 2.0); } } }
                let (a, b) = (dir(&n, c.e, if c.way > 0.0 { l } else { 0.0 }, c.way), dir(&n, f, if way > 0.0 { 0.0 } else { n.len[f as usize] }, way)); let turn = a[0] * b[0] + a[1] * b[1]; if turn < 0.9 { want = want.min(3.2 + turn.max(0.0) * 6.0 + left * 0.35); } } }
            if let Some(sig) = n.sig.get(&c.e) { for (s, g) in sig { let d = (s - c.s) * c.way - kind.len / 2.0 - 3.2; if d > -1.5 && light_state(*g, t) != 2 && d > c.v * c.v / 11.0 - 1.0 { gap = gap.min(d); } } }
            { let (dx, dz) = (x - c.x, z - c.z); let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); let (a, b) = (dx * hx + dz * hz, dx * hz - dz * hx); if a > 0.0 && a < 22.0 && b.abs() < kind.half + 0.75 { gap = gap.min(a - kind.len / 2.0 - 1.9); } }
            let goal = want.min((gap.max(0.0) * 1.1).min((2.0 * 2.6 * gap.max(0.0)).sqrt())); c.v += (goal - c.v).clamp(-7.0 * dt, 2.2 * dt); c.v = c.v.max(0.0); c.wait = if c.v < 0.1 { c.wait + dt } else { 0.0 }; c.s += c.v * c.way * dt; c.roll += c.v * dt;
            if c.s < 0.0 || c.s > l { let over = if c.s < 0.0 { -c.s } else { c.s - l }; let Some((f, way)) = c.next.take() else { c.wait = 99.0; continue }; c.e = f; c.way = way; let l = n.len[f as usize]; c.s = if way > 0.0 { over.min(l) } else { (l - over).max(0.0) }; c.lane = lane(&n, f, way, kind, hash(f as i32, c.kind as i32)); }
            let p = spot(&n, c.e, c.s, c.way, c.lane); let k = 1.0 - (-dt * (c.v * 0.55 + 0.4)).exp(); let (ox, oz) = (c.x, c.z); let ahead = [p[0] + p[2] * 1.5 - c.x, p[1] + p[3] * 1.5 - c.z]; c.x += (p[0] - c.x) * k; c.z += (p[1] - c.z) * k; let _ = (ox, oz); if c.v > 0.05 { c.yaw += crate::bike::angle_to(c.yaw, ahead[0].atan2(-ahead[1])) * (1.0 - (-dt * c.v * 0.7).exp()); }
        }
        for p in &mut self.peds {
            let v = if p.stand > 0.0 { p.stand -= dt; 0.0 } else { p.speed }; let near = (p.x - x).hypot(p.z - z); if near < 5.0 && (p.x - x) * fx + (p.z - z) * fz > 0.0 { let side = ((p.x - x) * -fz + (p.z - z) * fx).signum(); p.x += -fz * side * dt * 1.4; p.z += fx * side * dt * 1.4; }
            p.s += v * p.way * dt; p.phase = (p.phase + v * dt / 1.45).fract(); let l = n.len[p.e as usize]; if p.s < 0.0 || p.s > l { let Some((f, way)) = walk_on(&n, p.e, p.way, hash(p.e as i32, p.who as i32)) else { p.way = -p.way; p.side = -p.side; p.s = p.s.clamp(0.0, l); continue }; p.e = f; p.way = way; p.s = if way > 0.0 { 0.0 } else { n.len[f as usize] }; }
            let o = n.at(p.e, p.s); let k = (n.w[p.e as usize] / 2.0 + p.off) * p.side * p.way; let (tx, tz) = (o.x - o.dz * k, o.z + o.dx * k); let (dx, dz) = (tx - p.x, tz - p.z); let d = dx.hypot(dz); if d > 0.02 { let m = (p.speed * 1.5 * dt).min(d); if v > 0.0 { let (nx, nz) = (p.x + dx / d * m, p.z + dz / d * m); if st.surface(nx, nz) < 0 && st.surface(p.x, p.z) >= 0 { p.off = (p.off - dt * 1.5).max(0.4); } else { p.x = nx; p.z = nz; } let yaw = if d > 0.6 { dx.atan2(-dz) } else { (o.dx * p.way).atan2(-o.dz * p.way) }; p.yaw += crate::bike::angle_to(p.yaw, yaw) * (1.0 - (-dt * 6.0).exp()); } }
        }
    }
    /// What the rider touches: pushes them out, and says how hard.
    pub fn touch(&self, p: &mut [f32; 2]) -> bool {
        let mut hit = false; for c in &self.cars { let k = &KINDS[c.kind]; let (dx, dz) = (p[0] - c.x, p[1] - c.z); if dx.hypot(dz) > k.len / 2.0 + 1.0 { continue; } let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); let (a, b) = (dx * hx + dz * hz, -dx * hz + dz * hx); let (ea, eb) = (k.len / 2.0 + 0.4 - a.abs(), k.half + 0.35 - b.abs()); if ea > 0.0 && eb > 0.0 { hit = true; if ea < eb { let q = ea * a.signum(); p[0] += hx * q; p[1] += hz * q; } else { let q = eb * b.signum(); p[0] -= hz * q; p[1] += hx * q; } } } hit
    }
    fn bring_car(&mut self, n: &Net, x: f32, z: f32, from: f32) {
        let (a, d) = (self.r() * 6.283, from + self.r() * (390.0 - from)); let max = if self.r() < 0.75 { 5 } else { 6 }; let Some(q) = n.nearest(x + a.cos() * d, z + a.sin() * d, 40.0, max) else { return }; let e = q.e as usize; if n.w[e] < 4.0 || n.len[e] < 8.0 { return; }
        let mut pick = self.r() * KINDS.iter().map(|k| k.share).sum::<f32>(); let kind = KINDS.iter().position(|k| { pick -= k.share; pick <= 0.0 }).unwrap_or(0); if KINDS[kind].len > 6.0 && n.w[e] < 8.0 { return; } let way = if n.one[e] || self.r() < 0.5 { 1.0 } else { -1.0 }; let ln = lane(n, q.e, way, &KINDS[kind], self.r()); let p = spot(n, q.e, q.s, way, ln); if (p[0] - x).hypot(p[1] - z) < 14.0 || self.cars.iter().any(|c| (c.x - p[0]).hypot(c.z - p[1]) < 9.0 + KINDS[kind].len / 2.0) { return; }
        let col = if KINDS[kind].white { 0xf1f1ee } else { crate::cell::BODY[(self.r() * 20.0) as usize % 20] }; let temper = 0.8 + self.r() * 0.3; self.cars.push(Car { kind, e: q.e, way, s: q.s, lane: ln, v: 4.0, x: p[0], z: p[1], yaw: p[2].atan2(-p[3]), tint: rgba(hex(col), 0.0), next: None, roll: 0.0, wait: 0.0, temper });
    }
    fn bring_ped(&mut self, n: &Net, st: &Streets, x: f32, z: f32, from: f32) {
        let (a, d) = (self.r() * 6.283, from + self.r() * (125.0 - from)); let Some(q) = n.nearest(x + a.cos() * d, z + a.sin() * d, 30.0, 9) else { return }; let side = if self.r() < 0.5 { 1.0 } else { -1.0 }; let way = if self.r() < 0.5 { 1.0 } else { -1.0 }; let off = 0.9 + self.r() * 2.4; let k = (n.w[q.e as usize] / 2.0 + off) * side * way; let (px, pz) = (q.at.x - q.at.dz * k, q.at.z + q.at.dx * k); if st.surface(px, pz) != 1 { return; }
        let who = (self.r() * self.who.len() as f32) as usize % self.who.len(); let stand = if self.r() < 0.16 { 20.0 + self.r() * 60.0 } else { 0.0 }; let (phase, speed) = (self.r(), self.who[who] * (0.9 + self.r() * 0.2)); let turn = if stand > 0.0 { self.r() * 6.283 } else { (q.at.dx * way).atan2(-q.at.dz * way) }; self.peds.push(Ped { who, e: q.e, way, side, off, s: q.s, x: px, z: pz, yaw: turn, phase, speed, stand });
    }
}
fn dir(n: &Net, e: u32, s: f32, way: f32) -> [f32; 2] { let o = n.at(e, s); [o.dx * way, o.dz * way] }
fn spot(n: &Net, e: u32, s: f32, way: f32, lane: f32) -> [f32; 4] { let o = n.at(e, s); let (dx, dz) = (o.dx * way, o.dz * way); [o.x - dz * lane, o.z + dx * lane, dx, dz] }
/// Metres to the right of the middle, as the driver sees it.
fn lane(n: &Net, e: u32, way: f32, k: &Kind, r: f32) -> f32 {
    let i = e as usize; let h = n.w[i] / 2.0; let (right, left) = if way > 0.0 { (n.parked[i] & 2 > 0, n.parked[i] & 1 > 0) } else { (n.parked[i] & 1 > 0, n.parked[i] & 2 > 0) }; let b = h - if right { 2.05 } else { 0.2 }; let a = if n.one[i] { -h + if left { 2.05 } else { 0.2 } } else { 0.0 }; if b - a < 1.0 { return (a + b) / 2.0; }
    if k.slow < 6.0 { return b - 0.7; } let lanes = ((b - a) / 2.9).floor().clamp(1.0, 5.0); let j = if k.len > 6.0 { lanes - 1.0 } else { (r * lanes).floor().min(lanes - 1.0) }; a + (b - a) * (j + 0.5) / lanes
}
fn choose(n: &Net, e: u32, way: f32, r: f32) -> Option<(u32, f32)> {
    let v = if way > 0.0 { n.b[e as usize] } else { n.a[e as usize] }; let h = dir(n, e, if way > 0.0 { n.len[e as usize] } else { 0.0 }, way); let mut l: Vec<(u32, f32, f32)> = Vec::new();
    for &f in &n.adj[v as usize] { if f == e || n.rank[f as usize] > 6 || n.len[f as usize] < 0.5 { continue; } let w = if n.a[f as usize] == v { 1.0 } else { -1.0 }; if w < 0.0 && n.one[f as usize] { continue; } let d = dir(n, f, if w > 0.0 { 0.0 } else { n.len[f as usize] }, w); let c = d[0] * h[0] + d[1] * h[1]; if c < -0.75 { continue; } l.push((f, w, if c > 0.8 { 3.0 } else { 1.0 } * if n.rank[f as usize] <= n.rank[e as usize] { 1.4 } else { 0.7 })); }
    let mut p = r * l.iter().map(|q| q.2).sum::<f32>(); l.iter().find(|q| { p -= q.2; p <= 0.0 }).or(l.last()).map(|q| (q.0, q.1))
}
fn walk_on(n: &Net, e: u32, way: f32, r: f32) -> Option<(u32, f32)> { let v = if way > 0.0 { n.b[e as usize] } else { n.a[e as usize] }; let l: Vec<u32> = n.adj[v as usize].iter().copied().filter(|f| *f != e && n.len[*f as usize] > 1.0).collect(); let f = *l.get((r * l.len() as f32) as usize)?; Some((f, if n.a[f as usize] == v { 1.0 } else { -1.0 })) }
