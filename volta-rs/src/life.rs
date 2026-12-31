// Who else is on the road: cars, motorbikes and cyclists that keep right, follow each other, stop at red and wait behind the buses of the timetable. After src/traffic.js.
use crate::models::{hex, rgba};
use crate::world::{hash, light_state, Net, Streets};
use std::collections::HashMap;

pub struct Kind { pub id: &'static str, share: f32, pub len: f32, pub half: f32, slow: f32, white: bool }
pub const KINDS: [Kind; 11] = [k("taxi_bcn", 20., 4.65, 0.92, 99., true), k("moto_scooter", 16., 1.9, 0.42, 9., false), k("cyclist", 9., 1.8, 0.4, 5., false), k("van_white_bcn", 6., 4.4, 0.95, 99., true), k("car_hatch", 9., 4.15, 0.9, 99., false), k("car_saloon", 5., 4.7, 0.93, 99., false), k("car_suv", 7., 4.5, 0.94, 99., false), k("car_small", 8., 3.85, 0.88, 99., false), k("car_electric", 4., 4.7, 0.94, 99., false), k("tmb_bus", 0., 12., 1.27, 8., true), k("white_van", 5., 5.55, 1.02, 99., true)];
const fn k(id: &'static str, share: f32, len: f32, half: f32, slow: f32, white: bool) -> Kind { Kind { id, share, len, half, slow, white } }

pub struct Car { pub kind: usize, /** no two alike, for the ears */ pub id: u32, e: u32, way: f32, s: f32, lane: f32, pub v: f32, pub x: f32, pub z: f32, pub yaw: f32, pub tint: u32, next: Option<(u32, f32)>, pub roll: f32, wait: f32, temper: f32, /** how far it moves over to pass a bicycle */ dodge: f32, pub push: [f32; 3], pub shoved: f32, pub stun: f32, /** on a road below the street: how high, and how far under it */ pub low: Option<(f32, f32, bool)> }
impl Car { pub fn deep(&self) -> bool { self.low.is_some_and(|l| l.1 > 0.6) } }
/// Something on the road that is not of this traffic: where, its heading, half its length.
pub type Other = (f32, f32, f32, f32);
pub struct Life { pub cars: Vec<Car>, seed: i32, pub wish: usize, mix: [f32; 11] }

impl Life {
    pub fn new() -> Life { Life { cars: Vec::new(), seed: 1, wish: 90, mix: [1.0; 11] } }
    fn r(&mut self) -> f32 { self.seed = self.seed.wrapping_add(1); hash(self.seed, 77) }
    /// How many are about at this hour, and who: vans deliver on working mornings, taxis own the night, cyclists go to work and stay in when it rains.
    pub fn suit(&mut self, w: &crate::clock::Week, wet: bool) {
        self.wish = (105.0 * w.cars) as usize; let h = w.h; let on = |a: f32, b: f32| (a..b).contains(&h); let night = !on(6.0, 22.0); let work = !w.free; let van = if work && on(6.5, 14.0) { 1.9 } else if work && on(14.0, 19.0) { 1.0 } else { 0.12 }; let rush = work && (on(7.3, 9.6) || on(17.0, 20.0)); let taxi = if night { 2.6 } else if work { 1.0 } else { 1.2 }; let bike = if wet { 0.25 } else if night { 0.35 } else if rush { 1.7 } else { 1.0 }; let moto = if wet { 0.5 } else if rush { 1.5 } else if night { 0.7 } else { 1.0 };
        for (k, m) in KINDS.iter().zip(&mut self.mix) { *m = match k.id { "taxi_bcn" => taxi, "moto_scooter" => moto, "cyclist" => bike, i if i.contains("van") => van, _ => 1.0 }; }
    }
    /// Moves everybody on by dt. (x, z): the middle of what is looked at.
    pub fn update(&mut self, dt: f32, t: f64, st: &Streets, x: f32, z: f32, others: &[Other]) {
        let n = st.net.clone();
        self.cars.retain(|c| (c.x - x).hypot(c.z - z) < 430.0 && c.wait < 60.0); if self.cars.len() > self.wish + 4 { if let Some(k) = self.cars.iter().position(|c| (c.x - x).hypot(c.z - z) > 260.0) { self.cars.swap_remove(k); } }
        let first = self.cars.is_empty(); for _ in 0..if first { 400 } else { 3 } { if self.cars.len() < self.wish { self.bring_car(&n, &st.low, x, z, if first { 25.0 } else { 190.0 }); } }
        // who drives where: the queue on every side of every street
        let mut rows: HashMap<(u32, bool), Vec<[f32; 5]>> = HashMap::new(); for c in &self.cars { let k = &KINDS[c.kind]; rows.entry((c.e, c.way > 0.0)).or_default().push([c.s, c.v, k.len, c.lane - c.dodge, k.half]); } let all: Vec<[f32; 7]> = self.cars.iter().map(|c| { let k = &KINDS[c.kind]; [c.x, c.z, c.yaw, k.len / 2.0, k.half, c.v, c.id as f32] }).collect(); let mut near: crate::world::Grid<u32> = crate::world::Grid::new(12.0); for (i, q) in all.iter().enumerate() { near.add((0, 0), i as u32, q[0], q[1], q[0], q[1]); }
        for c in &mut self.cars {
            let kind = &KINDS[c.kind]; let e = c.e as usize; let l = n.len[e]; let left = if c.way > 0.0 { l - c.s } else { c.s }; let mut want = (n.speed[e] * c.temper).min(kind.slow).min(14.0); let mut gap = f32::MAX;
            if c.next.is_none() { c.next = choose(&n, c.e, c.way, hash(c.e as i32, c.s as i32 + c.kind as i32)); }
            let mut aside = 0.0f32; if let Some(q) = rows.get(&(c.e, c.way > 0.0)) { for [s, v, len, lane, half] in q { let d = (s - c.s) * c.way; if d < -6.0 || d == 0.0 { continue; } let slow = *half < 0.45 && *v < 7.0 && kind.half > 0.6 && *lane >= c.lane; if slow && d < 22.0 { aside = aside.max((c.lane + kind.half + 0.35 + half - lane).clamp(0.0, 1.5)); } if d > 0.01 && (lane - (c.lane - c.dodge)).abs() < half + kind.half + 0.12 { gap = gap.min(d - (len + kind.len) / 2.0 + v * 0.3); } } } c.dodge += (aside - c.dodge).clamp(-0.7 * dt, 0.9 * dt) * if c.v > 0.4 { 1.0 } else { 0.0 };
            if let Some((f, way)) = c.next { if left < 26.0 { for ((e2, w2), q) in &rows { if *e2 == f && *w2 == (way > 0.0) { for [s, _, len, ..] in q { let d = left + if way > 0.0 { *s } else { n.len[f as usize] - s }; gap = gap.min(d - (len + kind.len) / 2.0); } } }
                let (a, b) = (dir(&n, c.e, if c.way > 0.0 { l } else { 0.0 }, c.way), dir(&n, f, if way > 0.0 { 0.0 } else { n.len[f as usize] }, way)); let turn = a[0] * b[0] + a[1] * b[1]; if turn < 0.9 { want = want.min(3.2 + turn.max(0.0) * 6.0 + left * 0.35); } } }
            if let Some(sig) = n.sig.get(&c.e) { for (s, g) in sig { let d = (s - c.s) * c.way - kind.len / 2.0 - 3.2; if d > -1.5 && light_state(*g, t) != 2 && d > c.v * c.v / 11.0 - 1.0 { gap = gap.min(d); } } }
            { let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); if c.deep() == st.low.under() { for (ox, oz, turn, half) in others { let (dx, dz) = (ox - c.x, oz - c.z); let (a, b) = (dx * hx + dz * hz, dx * hz - dz * hx); let (s, k) = (turn - c.yaw).sin_cos(); let (long, wide) = if *half > 2.0 { (half * k.abs() + 1.28 * s.abs(), 0.3 + half * s.abs() + 1.28 * k.abs()) } else { (*half, 0.75) }; if a > 0.0 && a < 24.0 + long && b.abs() < kind.half + wide { gap = gap.min(a - long - kind.len / 2.0 - 1.4); } } } }
            // where streets cross or join: whoever is before the nose, from whatever street. Of two in each other's way the older one goes first
            if c.v > 0.05 || c.wait < 9.0 { let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); let look = 3.0 + c.v * 1.1; near.near(c.x + hx * 4.0, c.z + hz * 4.0, 12.0, |i| { let o = &all[i as usize]; if o[6] == c.id as f32 { return; } let (dx, dz) = (o[0] - c.x, o[1] - c.z); let (a, b) = (dx * hx + dz * hz, dx * hz - dz * hx); let turn = (o[2] - c.yaw).cos(); let (long, wide) = (o[3] * turn.abs() + o[4] * (1.0 - turn * turn).max(0.0).sqrt(), o[4] * turn.abs() + o[3] * (1.0 - turn * turn).max(0.0).sqrt()); let free = a - long - kind.len / 2.0; if a <= 0.0 || free > look || b.abs() > wide + kind.half + 0.1 || turn < -0.7 { return; } let (ax, az) = (o[2].sin(), -o[2].cos()); let mutual = (-dx * ax - dz * az) > 0.0; if mutual && (c.id as f32) < o[6] { return; } gap = gap.min(free - 0.5); }); }
            if c.stun > 0.0 { c.stun -= dt; want = 0.0; } if c.shoved > 0.05 { let mut q = [c.x + c.push[0] * dt, c.z + c.push[1] * dt]; if c.deep() == st.low.under() { st.resolve(&mut q, kind.half); } (c.x, c.z) = (q[0], q[1]); c.yaw += c.push[2] * dt; let k = (-dt * 2.4).exp(); c.push = c.push.map(|v| v * k); c.shoved = c.push[0].hypot(c.push[1]); }
            let goal = want.min((gap.max(0.0) * 1.1).min((2.0 * 2.6 * gap.max(0.0)).sqrt())); c.v += (goal - c.v).clamp(-7.0 * dt, 2.2 * dt); c.v = c.v.max(0.0); c.wait = if c.v < 0.1 { c.wait + dt } else { 0.0 }; c.s += c.v * c.way * dt; c.roll += c.v * dt;
            if c.s < 0.0 || c.s > l { let over = if c.s < 0.0 { -c.s } else { c.s - l }; let Some((f, way)) = c.next.take() else { c.wait = 99.0; continue }; c.e = f; c.way = way; let l = n.len[f as usize]; c.s = if way > 0.0 { over.min(l) } else { (l - over).max(0.0) }; c.lane = lane(&n, f, way, kind, hash(f as i32, c.kind as i32)); }
            c.low = st.low.on(c.e, c.s); let p = spot(&n, c.e, c.s, c.way, c.lane - c.dodge); let k = if c.stun > 0.0 { 0.0 } else { 1.0 - (-dt * (c.v * 0.55 + if c.v < 0.1 { 0.0 } else { 0.4 })).exp() }; let (ox, oz) = (c.x, c.z); let ahead = [p[0] + p[2] * 1.5 - c.x, p[1] + p[3] * 1.5 - c.z]; c.x += (p[0] - c.x) * k; c.z += (p[1] - c.z) * k; let _ = (ox, oz); if c.v > 0.05 { c.yaw += crate::bike::angle_to(c.yaw, ahead[0].atan2(-ahead[1])) * (1.0 - (-dt * c.v * 0.7).exp()); }
        }
    }
    /// The player's car, a box, runs into others: they are thrown aside and stand there for a while. Gives how hard it was, and where to.
    pub fn ram(&mut self, under: bool, x: f32, z: f32, yaw: f32, long: f32, wide: f32, v: [f32; 2]) -> Option<(f32, [f32; 2])> {
        let mut out = None; for c in &mut self.cars { let k = &KINDS[c.kind]; if c.deep() != under || (c.x - x).hypot(c.z - z) > (long + k.len) / 2.0 + 1.0 { continue; } let Some((n, deep)) = apart([x, z, yaw, long / 2.0, wide], [c.x, c.z, c.yaw, k.len / 2.0, k.half]) else { continue }; let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); let rel = (v[0] - hx * c.v - c.push[0]) * n[0] + (v[1] - hz * c.v - c.push[1]) * n[1]; let light = if k.len < 2.5 { 1.0 } else { 0.55 }; c.x += n[0] * deep * 0.6; c.z += n[1] * deep * 0.6;
            if rel > 0.6 { let f = rel * light; c.push[0] += n[0] * f; c.push[1] += n[1] * f; let arm = [x - c.x, z - c.z]; c.push[2] += ((arm[0] * n[1] - arm[1] * n[0]) * f * 0.35).clamp(-3.0, 3.0); c.shoved = 1.0; c.stun = 2.0 + rel * 0.25; c.v *= 0.2; } if out.is_none_or(|o: (f32, [f32; 2])| rel > o.0) { out = Some((rel.max(0.0), [-n[0] * deep * 0.5, -n[1] * deep * 0.5])); } } out
    }
    /// What the rider touches: pushes them out, and says how hard.
    pub fn touch(&self, under: bool, p: &mut [f32; 2]) -> bool {
        let mut hit = false; for c in &self.cars { if c.deep() != under { continue; } let k = &KINDS[c.kind]; let (dx, dz) = (p[0] - c.x, p[1] - c.z); if dx.hypot(dz) > k.len / 2.0 + 1.0 { continue; } let (hx, hz) = (c.yaw.sin(), -c.yaw.cos()); let (a, b) = (dx * hx + dz * hz, -dx * hz + dz * hx); let (ea, eb) = (k.len / 2.0 + 0.4 - a.abs(), k.half + 0.35 - b.abs()); if ea > 0.0 && eb > 0.0 { hit = true; if ea < eb { let q = ea * a.signum(); p[0] += hx * q; p[1] += hz * q; } else { let q = eb * b.signum(); p[0] -= hz * q; p[1] += hx * q; } } } hit
    }
    fn bring_car(&mut self, n: &Net, low: &crate::below::Below, x: f32, z: f32, from: f32) {
        let (a, d) = (self.r() * 6.283, from + self.r() * (390.0 - from)); let max = if self.r() < 0.75 { 5 } else { 6 }; let (px, pz) = (x + a.cos() * d, z + a.sin() * d); let down = self.r() < if low.under() { 0.75 } else { 0.3 }; let Some(q) = low.edge(px, pz, 40.0).filter(|_| down).or_else(|| n.nearest(px, pz, 40.0, max).map(|q| (q.e, q.s))) else { return }; let e = q.0 as usize; if n.w[e] < 4.0 || n.len[e] < 8.0 { return; }
        let share = |k: usize| KINDS[k].share * self.mix[k]; let all: f32 = (0..KINDS.len()).map(share).sum(); let mut pick = hash(self.seed.wrapping_add(1), 77) * all; let kind = (0..KINDS.len()).position(|k| { pick -= share(k); pick <= 0.0 }).unwrap_or(0); self.seed = self.seed.wrapping_add(1); if KINDS[kind].len > 6.0 && n.w[e] < 8.0 || KINDS[kind].id == "cyclist" && (n.rank[e] == 0 || low.on(q.0, q.1).is_some_and(|l| l.1 > 0.6)) { return; } let way = if n.one[e] || self.r() < 0.5 { 1.0 } else { -1.0 }; let ln = lane(n, q.0, way, &KINDS[kind], self.r()); let p = spot(n, q.0, q.1, way, ln); if (p[0] - x).hypot(p[1] - z) < 14.0 || self.cars.iter().any(|c| (c.x - p[0]).hypot(c.z - p[1]) < 9.0 + KINDS[kind].len / 2.0) { return; }
        let col = if KINDS[kind].white { 0xf1f1ee } else { crate::cell::BODY[(self.r() * 20.0) as usize % 20] }; let temper = 0.8 + self.r() * 0.3; self.cars.push(Car { kind, id: self.seed as u32, e: q.0, way, s: q.1, lane: ln, v: 4.0, x: p[0], z: p[1], yaw: p[2].atan2(-p[3]), tint: rgba(hex(col), 0.0), next: None, roll: 0.0, wait: 0.0, temper, dodge: 0.0, push: [0.0; 3], shoved: 0.0, stun: 0.0, low: low.on(q.0, q.1) });
    }
}
/// The shortest way out of each other for two boxes [x, z, yaw, half length, half width]: from the first to the second, and how far.
pub fn apart(a: [f32; 5], b: [f32; 5]) -> Option<([f32; 2], f32)> { let ax = |q: &[f32; 5]| { let (s, c) = (q[2].sin(), -q[2].cos()); [[s, c], [-c, s]] }; let (p, q) = (ax(&a), ax(&b)); let d = [b[0] - a[0], b[1] - a[1]]; let mut best: Option<([f32; 2], f32)> = None; for n in [p[0], p[1], q[0], q[1]] { let r = |x: &[[f32; 2]; 2], h: &[f32; 5]| (x[0][0] * n[0] + x[0][1] * n[1]).abs() * h[3] + (x[1][0] * n[0] + x[1][1] * n[1]).abs() * h[4]; let s = d[0] * n[0] + d[1] * n[1]; let o = r(&p, &a) + r(&q, &b) - s.abs(); if o <= 0.0 { return None; } if best.is_none_or(|b| o < b.1) { let k = if s < 0.0 { -1.0 } else { 1.0 }; best = Some(([n[0] * k, n[1] * k], o)); } } best }
fn dir(n: &Net, e: u32, s: f32, way: f32) -> [f32; 2] { let o = n.at(e, s); [o.dx * way, o.dz * way] }
fn spot(n: &Net, e: u32, s: f32, way: f32, lane: f32) -> [f32; 4] { let o = n.at(e, s); let (dx, dz) = (o.dx * way, o.dz * way); [o.x - dz * lane, o.z + dx * lane, dx, dz] }
/// Metres to the right of the middle, as the driver sees it.
pub fn lane(n: &Net, e: u32, way: f32, k: &Kind, r: f32) -> f32 {
    let i = e as usize; let h = n.w[i] / 2.0; let (right, left) = if way > 0.0 { (n.parked[i] & 2 > 0, n.parked[i] & 1 > 0) } else { (n.parked[i] & 1 > 0, n.parked[i] & 2 > 0) }; let b = h - if right { 2.05 } else { 0.2 }; let a = if n.one[i] { -h + if left { 2.05 } else { 0.2 } } else { 0.0 }; if b - a < 1.0 { return (a + b) / 2.0; }
    if k.slow < 6.0 { return b - 0.7; } let lanes = ((b - a) / 2.9).floor().clamp(1.0, 5.0); let j = if k.len > 6.0 { lanes - 1.0 } else { (r * lanes).floor().min(lanes - 1.0) }; a + (b - a) * (j + 0.5) / lanes
}
fn choose(n: &Net, e: u32, way: f32, r: f32) -> Option<(u32, f32)> {
    let v = if way > 0.0 { n.b[e as usize] } else { n.a[e as usize] }; let h = dir(n, e, if way > 0.0 { n.len[e as usize] } else { 0.0 }, way); let mut l: Vec<(u32, f32, f32)> = Vec::new();
    for &f in &n.adj[v as usize] { if f == e || n.rank[f as usize] > 6 || n.len[f as usize] < 0.5 { continue; } let w = if n.a[f as usize] == v { 1.0 } else { -1.0 }; if w < 0.0 && n.one[f as usize] { continue; } let d = dir(n, f, if w > 0.0 { 0.0 } else { n.len[f as usize] }, w); let c = d[0] * h[0] + d[1] * h[1]; if c < -0.75 { continue; } l.push((f, w, if c > 0.8 { 3.0 } else { 1.0 } * if n.rank[f as usize] <= n.rank[e as usize] { 1.4 } else { 0.7 })); }
    let mut p = r * l.iter().map(|q| q.2).sum::<f32>(); l.iter().find(|q| { p -= q.2; p <= 0.0 }).or(l.last()).map(|q| (q.0, q.1))
}
