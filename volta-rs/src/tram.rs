// The tram: its cars, its rails and platforms in the street, and the inspectors on board. Lines, stops and hours come from data/tram.json (bake/tram.py).
use crate::cell::{surface, Ctx, Maker};
use crate::t;
use crate::game::Game;
use crate::models::{nm, rgba, Library, V};
use crate::transit::{Run, TRAM};
use crate::under::{Series, Stock};
use crate::world::{hash, Key, KERB};
use serde_json::Value;

const W: f32 = 1.325; const FLOOR: f32 = 0.34; const TOP: f32 = 3.25; pub const DECK: f32 = 0.27;
const WHITE: [f32; 3] = [0.80, 0.82, 0.80]; const GREEN: [f32; 3] = [0.0, 0.17, 0.12]; const LIME: [f32; 3] = [0.36, 0.55, 0.03]; const DARK: [f32; 3] = [0.018, 0.02, 0.022]; const STEEL: [f32; 3] = [0.45, 0.46, 0.47];

#[derive(Default)] struct Car { v: Vec<V>, i: Vec<u32> }
impl Car {
    fn quad(&mut self, q: [[f32; 3]; 4], n: [f32; 3], c: [f32; 3], m: u32) { let o = self.v.len() as u32; for p in q { self.v.push(V { pos: p, nm: nm(n, m), col: rgba(c, 1.0), uv: 0 }); } self.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); }
    fn block(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], m: u32) { for k in 0..3 { let (e, f) = ((k + 1) % 3, (k + 2) % 3); for (y, d) in [(a[k], -1.0), (b[k], 1.0)] { let q = [(a[e], a[f]), (b[e], a[f]), (b[e], b[f]), (a[e], b[f])].map(|(s, t)| { let mut p = [0.0; 3]; p[k] = y; p[e] = s; p[f] = t; p }); let mut n = [0.0; 3]; n[k] = d; self.quad(q, n, c, m); } } }
    /// A panel of the side wall, from z0 to z1 and from y0 to y1.
    fn panel(&mut self, s: f32, z: [f32; 2], y: [f32; 2], c: [f32; 3], m: u32) { let (a, b) = if s > 0.0 { (W - 0.07, W) } else { (-W, -W + 0.07) }; self.block([a, y[0], z[0]], [b, y[1], z[1]], c, m); }
}
/// One car: half its length, its doors (middle and half width) and whether it has a driver's end. open: which side's doors stand open.
fn car(half: f32, doors: &[(f32, f32)], cab: bool, open: f32) -> Car {
    let mut c = Car::default(); let front = if cab { -half + 2.0 } else { -half + 0.12 }; let back = half - 0.12;
    c.block([-W + 0.02, 0.2, front], [W - 0.02, FLOOR, back], [0.14, 0.145, 0.15], 0); c.block([-W + 0.05, TOP - 0.10, front], [W - 0.05, TOP, back], [0.62, 0.63, 0.62], 0); c.block([-0.95, TOP, front + 0.4], [0.95, TOP + 0.32, back - 0.3], [0.40, 0.42, 0.42], 0);
    for x in [-0.55f32, 0.55] { c.block([x - 0.06, TOP - 0.125, front + 0.2], [x + 0.06, TOP - 0.10, back - 0.2], [0.95, 0.97, 1.0], 6); }
    for s in [-1.0f32, 1.0] {
        let mut z = front; let mut spans: Vec<[f32; 2]> = Vec::new(); for (m, w) in doors { spans.push([z, m - w]); z = m + w; } spans.push([z, back]);
        for [a, b] in spans { if b - a < 0.05 { continue; } c.panel(s, [a, b], [0.16, 0.42], GREEN, 9); c.panel(s, [a, b], [0.42, 1.02], WHITE, 9); c.panel(s, [a, b], [1.02, 1.08], LIME, 9); c.panel(s, [a, b], [2.45, TOP - 0.02], WHITE, 9); let n = ((b - a) / 1.7).round().max(1.0); let w = (b - a) / n; for k in 0..=n as i32 { let p = a + k as f32 * w; c.panel(s, [(p - 0.05).max(a), (p + 0.05).min(b)], [1.08, 2.45], DARK, 9); } c.panel(s, [a, b], [2.32, 2.45], DARK, 9); }
        for (m, w) in doors { c.panel(s, [m - w, m + w], [2.55, TOP - 0.02], WHITE, 9); c.panel(s, [m - w, m + w], [2.46, 2.55], DARK, 9); for e in [-1.0f32, 1.0] { let slid = if open == s { *w * 0.96 } else { 0.0 }; let (p, q) = (m + e * slid, m + e * (w + slid)); let (p, q) = (p.min(q), p.max(q)); let x = if open == s { 0.09 } else { 0.0 } * s; let (l, h) = if s > 0.0 { (W - 0.05 + x, W - 0.01 + x) } else { (-W + 0.01 + x, -W + 0.05 + x) }; c.block([l, 0.36, p], [h, 0.95, q], LIME, 9); c.block([l, 2.3, p], [h, 2.46, q], LIME, 9); for z in [p, q - 0.07] { c.block([l, 0.95, z], [h, 2.3, z + 0.07], LIME, 9); } }
            let x = s * (W - 0.22); for e in [-1.0f32, 1.0] { let z = m + e * (w + 0.12); c.block([x - 0.02, FLOOR, z - 0.02], [x + 0.02, TOP - 0.1, z + 0.02], [0.75, 0.62, 0.05], 3); } c.block([x - 0.08, 1.35, m - w - 0.22], [x + 0.08, 1.68, m - w - 0.08], [0.72, 0.30, 0.02], 0); c.block([x - 0.09, 1.55, m - w - 0.20], [x + 0.09, 1.62, m - w - 0.10], [0.1, 0.9, 0.3], 6); }
        // seats, two by two, between the doors
        let mut z = front + 0.3; while z < back - 0.6 { if doors.iter().all(|(m, w)| z + 0.55 < m - w - 0.25 || z - 0.05 > m + w + 0.25) { let (a, b) = if s > 0.0 { (0.36, W - 0.1) } else { (-W + 0.1, -0.36) }; c.block([a, FLOOR + 0.38, z], [b, FLOOR + 0.46, z + 0.46], [0.02, 0.20, 0.16], 0); c.block([a, FLOOR + 0.46, z + 0.42], [b, FLOOR + 1.02, z + 0.50], [0.02, 0.24, 0.19], 0); c.block([a + 0.1, FLOOR, z + 0.12], [b - 0.1, FLOOR + 0.38, z + 0.34], [0.25, 0.26, 0.27], 0); } z += 0.92; }
    }
    for x in [-0.62f32, 0.62] { c.block([x - 0.015, 2.12, front + 0.1], [x + 0.015, 2.15, back], [0.75, 0.62, 0.05], 3); }
    // the bellows
    for (a, b) in [(back - 0.02, half + 0.10)].into_iter().chain((!cab).then_some((-half - 0.10, front + 0.02))) { for s in [-1.0f32, 1.0] { c.block(if s > 0.0 { [W - 0.25, 0.25, a] } else { [-W + 0.12, 0.25, a] }, if s > 0.0 { [W - 0.12, 3.05, b] } else { [-W + 0.25, 3.05, b] }, [0.03; 3], 0); } c.block([-W + 0.12, 2.75, a], [W - 0.12, 3.05, b], [0.03; 3], 0); c.block([-W + 0.12, 0.22, a], [W - 0.12, FLOOR - 0.005, b], [0.10; 3], 0); }
    if cab { // the nose, drawn over rows of height and columns of width
        let rows = [(0.14f32, 0.10f32), (0.55, 0.0), (1.12, 0.08), (2.72, 0.72), (3.05, 0.98), (TOP + 0.05, 1.6)]; let cols = 8; let p = |r: usize, k: usize| { let t = (k as f32 / cols as f32 * 2.0 - 1.0) * 1.35; let (y, z) = rows[r]; let x = t.sin() / 1.35f32.sin() * (W - 0.01); let bend = (1.0 - t.cos()) * 1.05; [x, y, (-half + z + bend).min(-half + 2.02)] };
        for r in 0..rows.len() - 1 { let (col, m) = match r { 0 => (GREEN, 9), 1 => (WHITE, 9), 2 => (DARK, 4), 3 => (DARK, 4), _ => (WHITE, 9) }; for k in 0..cols { let q = [p(r, k), p(r, k + 1), p(r + 1, k + 1), p(r + 1, k)]; let e = |a: [f32; 3], b: [f32; 3]| [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let (u, v) = (e(q[0], q[2]), e(q[1], q[3])); let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-5); let f = if n[2] * 1.0 + n[0] * -q[0][0] * 0.5 > 0.0 { -1.0 } else { 1.0 } / l; c.quad(q, n.map(|v| v * f), col, m); let side = (k as f32 + 0.5 - cols as f32 / 2.0).abs(); if side > 3.0 && r > 1 && r < 4 { let _ = side; } }
            // from the glass back to the first door the wall is closed
            for s in [0, cols] { let (a, b) = (p(r, s), p(r + 1, s)); let x = a[0].signum(); c.quad([a, [a[0], a[1], -half + 2.02], [b[0], b[1], -half + 2.02], b], [x, 0.0, 0.0], col, m); } }
        c.block([-W + 0.08, FLOOR, -half + 2.0], [W - 0.08, TOP - 0.1, -half + 2.06], [0.30, 0.32, 0.32], 0); c.block([-0.4, FLOOR + 0.05, -half + 2.05], [0.4, 2.3, -half + 2.08], [0.16, 0.18, 0.18], 0); c.block([-0.75, 2.42, -half + 2.05], [0.75, 2.62, -half + 2.09], [0.95, 0.45, 0.05], 6);
        for s in [-1.0f32, 1.0] { c.block([s * 0.88 - 0.13, 0.70, -half + 0.22], [s * 0.88 + 0.13, 0.84, -half + 0.50], [1.0, 0.95, 0.85], 6); } c.block([-0.62, 2.76, -half + 0.60], [0.62, 2.98, -half + 0.80], [1.0, 0.50, 0.04], 6);
    }
    c
}
/// Puts the tram among the trains.
pub fn meshes(lib: &mut Library) -> Series {
    let kinds: [(&str, f32, &[(f32, f32)], bool); 3] = [("cab", 4.2, &[(-1.45, 0.42), (2.55, 0.65)], true), ("hang", 2.6, &[(0.0, 0.65)], false), ("mid", 2.4, &[], false)]; let mut s = Series { at: vec![4.2, 11.0, 16.0, 21.0, 27.8], kinds: ["cab", "hang", "mid", "hang", "cab"].map(String::from).to_vec(), length: 32.0, w: W, floor: FLOOR, mesh: Default::default(), doors: Default::default(), half: Default::default(), seats: Vec::new() };
    for (k, half, doors, cab) in kinds { let mut m = [0; 4]; for (n, open) in [0.0f32, -1.0, 1.0].into_iter().enumerate() { let c = car(half, doors, cab, open); let name = format!("train:tram/{k}/{n}"); lib.add(&name, &c.v, &c.i); m[n] = lib.find(&name).unwrap_or(0); }
        let (v, i) = crate::game::boxes(&[([0.0, 0.3, 0.0], [W, 0.13, half], 9, GREEN), ([0.0, 0.75, 0.0], [W, 0.32, half], 9, WHITE), ([0.0, 1.76, 0.0], [W - 0.02, 0.69, half], 4, DARK), ([0.0, 2.88, 0.0], [W, 0.43, half - if cab { 0.6 } else { 0.0 }], 9, WHITE)]); let name = format!("train:tram/{k}/far"); lib.add(&name, &v, &i); m[3] = lib.find(&name).unwrap_or(0);
        s.mesh.insert(k.into(), m); s.doors.insert(k.into(), doors.iter().map(|d| d.0).collect()); s.half.insert(k.into(), half); }
    for (i, k) in s.kinds.iter().enumerate() { let (_, half, doors, cab) = *kinds.iter().find(|q| q.0 == k).unwrap(); let g = if cab && i > 0 { -1.0 } else { 1.0 }; let (front, back) = (if cab { -half + 2.0 } else { -half + 0.12 }, half - 0.12); let mut z = front + 0.3; while z < back - 0.6 { if doors.iter().all(|(m, w)| z + 0.55 < m - w - 0.25 || z - 0.05 > m + w + 0.25) { for x in [-1.02f32, -0.58, 0.58, 1.02] { s.seats.push([s.at[i] + g * (z + 0.24), g * x, if g < 0.0 { std::f32::consts::PI } else { 0.0 }]); } } z += 0.92; } }
    s
}
pub fn stock(s: &mut Stock, tram: Series) { s.add("tram", tram, &["T1", "T2", "T3", "T4", "T5", "T6"]); }

/// The rails of a piece of the city, as segments.
pub fn rails(v: &Value) -> Vec<(bool, Vec<[f32; 2]>)> { crate::extra::list(v, "rail").iter().map(|r| (r[0].as_i64() == Some(1), crate::extra::ring(r, 1))).collect() }
/// Rails, the grass they lie in, wires and platforms.
pub fn lay(c: &Ctx, v: &Value, _key: Key, m: &mut Maker, rasters: &[(Key, Vec<i8>)], posts: &mut Vec<[f32; 2]>) {
    let steel = rgba([0.36, 0.35, 0.34], 1.0); let road = |x: f32, z: f32| surface(rasters, x, z) == 0; let halts = crate::extra::list(v, "halt"); let mut since = 14.0f32;
    for (wire, line) in rails(v) { for q in line.windows(2) { let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]); let l = dx.hypot(dz); if l < 0.05 { continue; } let d = [dx / l, dz / l]; let (x, z) = ((q[0][0] + q[1][0]) / 2.0, (q[0][1] + q[1][1]) / 2.0); let hard = road(x, z);
            if !hard && !road(q[0][0], q[0][1]) && !road(q[1][0], q[1][1]) { m.quad(x, z, d, l + 0.04, 2.7, KERB + 0.03, 15, 0); }
            let up = if hard { 0.025 } else { KERB + 0.055 }; for s in [-0.7175f32, 0.7175] { m.quad(x - d[1] * s, z + d[0] * s, d, l + 0.02, 0.09, up, 3, steel); m.quad(x - d[1] * s * 0.93, z + d[0] * s * 0.93, d, l + 0.02, 0.05, up - 0.004, 0, rgba([0.02; 3], 1.0)); }
            if wire { m.strip(&[q[0], q[1]], 5.62, 5.645, 0, rgba([0.03; 3], 1.0)); since += l; if since > 32.0 { for s in [-2.35f32, 2.35] { let p = [x - d[1] * s, z + d[0] * s]; if surface(rasters, p[0], p[1]) != 0 && !halts.iter().any(|h| { let f = |k: usize| h[k].as_f64().unwrap_or(0.0) as f32; (f(0) - p[0]).hypot(f(1) - p[1]) < 17.5 }) && posts.iter().all(|q| (q[0] - p[0]).hypot(q[1] - p[1]) > 3.0) { let h = c.land.height(p[0], p[1]); let col = rgba([0.17, 0.19, 0.19], 1.0); crate::cell::block(m, p[0], p[1], d, 0.08, 0.08, h, h + 6.5, col); let mid = [(p[0] + x) / 2.0, (p[1] + z) / 2.0]; crate::cell::block(m, mid[0], mid[1], [-d[1], d[0]], 1.2, 0.025, h + 6.0, h + 6.06, col); posts.push(p); since = 0.0; break; } } } } } }
    for h in halts { let f = |k: usize| h[k].as_f64().unwrap_or(0.0) as f32; let (x, z, d, s) = (f(0), f(1), [f(2), f(3)], f(4)); let at = |a: f32, o: f32| [x + d[0] * a - d[1] * s * o, z + d[1] * a + d[0] * s * o]; let slab = rgba([0.42, 0.40, 0.37], 1.0);
        for k in 0..8 { let p = at(-14.0 + k as f32 * 4.0, 2.78); m.quad(p[0], p[1], d, 4.02, 2.5, DECK, 14, rgba([0.55, 0.53, 0.50], 1.0)); let p = at(-14.0 + k as f32 * 4.0, 1.75); m.quad(p[0], p[1], d, 4.02, 0.32, DECK + 0.012, 0, rgba([0.75, 0.62, 0.08], 1.0)); } for o in [1.53, 4.03] { m.strip(&[at(-16.0, o), at(16.0, o)], 0.0, DECK, 18, slab); } for a in [-16.0, 16.0] { m.strip(&[at(a, 1.53), at(a, 4.03)], 0.0, DECK, 18, slab); }
        let g = c.land.height(x, z) + DECK; let dark = rgba([0.05, 0.055, 0.06], 1.0); let mut put = |a: f32, o: f32, w: f32, l: f32, y0: f32, y1: f32, col: u32| { let p = at(a, o); crate::cell::block(m, p[0], p[1], d, w, l, g + y0, g + y1, col); };
        for a in [-7.0f32, 5.0] { put(a, 3.2, 2.1, 0.85, 2.42, 2.52, dark); for e in [-1.9f32, 0.0, 1.9] { put(a + e, 3.85, 0.04, 0.04, 0.0, 2.42, dark); } put(a, 3.86, 1.9, 0.012, 2.05, 2.40, rgba([0.0, 0.17, 0.12], 1.0)); put(a, 3.86, 1.9, 0.012, 0.25, 0.45, dark); put(a, 3.5, 1.3, 0.2, 0.42, 0.48, rgba([0.30, 0.17, 0.08], 1.0)); for e in [-1.1f32, 1.1] { put(a + e, 3.5, 0.04, 0.16, 0.0, 0.42, dark); } }
        put(-2.2, 3.65, 0.35, 0.28, 0.0, 1.75, rgba([0.0, 0.17, 0.12], 1.0)); put(-2.2, 3.36, 0.24, 0.012, 1.0, 1.45, rgba([0.35, 0.5, 0.6], 1.0)); put(-14.6, 3.6, 0.05, 0.05, 0.0, 3.2, dark); put(-14.6, 3.6, 0.42, 0.05, 2.35, 3.2, rgba([0.0, 0.17, 0.12], 1.0)); for (a, o) in [(-2.2, 3.65), (-14.6, 3.6)] { posts.push(at(a, o)); }
    }
}

/// Those who check tickets on a tram: which tram, how long they have stood at somebody, and the two of them, (to the right, metres behind the front).
#[derive(Clone, Default)] pub struct Patrol { pub on: Option<Run>, pub stop: usize, pub two: Vec<[f32; 4]>, pub rest: f32, pub done: bool, pub force: bool }
impl Game {
    /// Stepping up into a tram.
    pub fn take_tram(&mut self, r: Run, back: f32, side: f32) {
        self.me.on = crate::game::me::Where::Train(r, back.clamp(2.7, 29.3), side * 0.5); self.deep = None; self.look = 0.0; self.visit.patrol = Patrol { on: Some(r), stop: self.tr.state(r, self.clock.t).map_or(0, |q| q.i), force: self.visit.patrol.force, ..Default::default() }; let l = self.tr.line(r).id.clone(); let to = self.tr.pattern(r).to.clone(); let ok = self.has_ticket();
        self.hear(if ok { "ding" } else { "click" }, 0.5); self.say(t!("{0} to {1}", l, to), if ok { t!("Ticket stamped. E: get off at a stop") } else { t!("No ticket. Inspectors get on now and then.") }, 4.5); self.done("transit");
    }
    /// Which side of a tram its platform is on.
    pub fn tram_side(&self, r: Run, i: usize) -> f32 { self.tr.stops[self.tr.pattern(r).stops[i] as usize].side }
    /// The inspectors get on, come closer from one passenger to the next, and get off again.
    pub fn patrol(&mut self, r: Run, back: f32, dt: f32) {
        let Some(q) = self.tr.state(r, self.clock.t) else { return }; let mut p = std::mem::take(&mut self.visit.patrol); if p.on != Some(r) { p = Patrol { on: Some(r), stop: q.i, ..Default::default() }; }
        if q.stands && q.open > 0.6 && p.stop != q.i { p.stop = q.i; if p.done { p = Patrol { on: Some(r), stop: q.i, ..Default::default() }; } else if p.two.is_empty() && (p.force || hash(r.r as i32 * 13 + (r.t / 60.0) as i32, 40 + q.i as i32) < 0.24) { let at = if back < 16.0 { 27.0 } else { 5.0 }; let s = self.tram_side(r, q.i); p.two = vec![[s * 0.7, at, 0.0, 0.0], [s * 0.2, at + 1.1, 0.0, 0.0]]; p.rest = 4.0; p.force = false; let has = self.has_ticket(); self.say(t!("Inspectors"), if has { t!("Two of them get on. You have your ticket.") } else { t!("Two of them get on at the other end. Get off before they reach you.") }, 5.0); self.hear("ding", 0.3); } }
        if !p.two.is_empty() { let d = back - p.two[0][1]; if p.rest > 0.0 { p.rest -= dt; } let go = p.done || d.abs() > 1.15; if p.rest <= 0.0 && go { let way = if p.done { -d.signum() } else { d.signum() }; let v = 0.9 * dt; for (k, g) in p.two.iter_mut().enumerate() { g[1] = (g[1] + way * v).clamp(2.8, 29.2); g[0] += (if k == 0 { 0.12 } else { -0.18 } - g[0]) * (dt * 2.0).min(1.0); g[2] = (g[2] + v / 1.45).fract(); g[3] = if way > 0.0 { std::f32::consts::PI } else { 0.0 }; } if (p.two[0][1] / 3.4).floor() != ((p.two[0][1] - way * v) / 3.4).floor() { p.rest = if p.done { 0.0 } else { 3.2 }; } }
            if d.abs() <= 1.2 && !p.done { p.done = true; p.rest = 5.0; for g in &mut p.two { g[3] = if d > 0.0 { std::f32::consts::PI } else { 0.0 }; } if self.has_ticket() { self.points += 10; self.say(t!("Ticket, please"), t!("All in order. Thank you, have a good day."), 4.5); self.hear("ding", 0.5); } else { self.visit.fined = 0.0; self.fine(); } } }
        self.visit.patrol = p;
    }
    /// Getting off with the inspectors still on board and no ticket.
    pub fn slipped(&mut self) { if !self.visit.patrol.two.is_empty() && !self.visit.patrol.done && !self.has_ticket() { self.points += 25; self.count("dodge", 1.0); self.done("dodge"); self.say(t!("Just in time"), t!("The inspectors ride on without you. 25 points."), 4.0); } self.visit.patrol = Patrol::default(); }
}
pub fn is(g: &Game, r: Run) -> bool { g.tr.line(r).kind == TRAM }
