// The tracks along the hillside, over the city: beaten earth with its ruts, the bank cut into the slope, a fence where it falls away, benches with a view, and those who run and ride there. From data/trail.json (bake/trail.py).
use crate::cell::{block, Built, Ctx, Maker, Put};
use crate::game::Game;
use crate::models::{nm, rgba, Inst, V};
use crate::render::{Crowd, View};
use crate::wood::Woods;
use crate::world::{hash, Key, Land, CELL, KERB};
use glam::Vec3;
use std::collections::HashMap;

const HALF: f32 = 2.3; const EARTH: u32 = 27; const ROCK: u32 = 18;
/// A step of the track: where, which way, which side is uphill, how steep the hill is, and whether it is bare earth.
#[derive(Clone, Copy)] pub struct Step { p: [f32; 2], d: [f32; 2], up: f32, steep: f32, bare: bool }
#[derive(Default)] pub struct Trails { pub lines: Vec<Vec<Step>>, by: HashMap<Key, Vec<(u32, u32)>> }
const EACH: f32 = 3.0;
impl Trails {
    pub fn load(land: &Land) -> Trails {
        let j: Vec<Vec<f32>> = std::fs::read(format!("{}/data/trail.json", env!("CARGO_MANIFEST_DIR"))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let mut t = Trails::default();
        for l in j { let q: Vec<[f32; 3]> = l.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(); let mut m = vec![0.0f32]; for w in q.windows(2) { m.push(m[m.len() - 1] + (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])); } let long = m[m.len() - 1]; let n = (long / EACH).round().max(2.0) as usize; let mut k = 0;
            let mut p: Vec<([f32; 2], bool)> = (0..=n).map(|i| { let s = long * i as f32 / n as f32; while k + 2 < m.len() && m[k + 1] < s { k += 1; } let u = (s - m[k]) / (m[k + 1] - m[k]).max(1e-4); ([q[k][0] + (q[k + 1][0] - q[k][0]) * u, q[k][1] + (q[k + 1][1] - q[k][1]) * u], q[k][2] > 0.5) }).collect();
            for _ in 0..2 { let o = p.clone(); for i in 1..n { for a in 0..2 { p[i].0[a] = (o[i - 1].0[a] + 2.0 * o[i].0[a] + o[i + 1].0[a]) / 4.0; } } }
            let mut s: Vec<Step> = (0..=n).map(|i| { let (a, b) = (p[i.saturating_sub(1)].0, p[(i + 1).min(n)].0); let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-3); let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let q = p[i].0; let h = |o: f32| land.height(q[0] - d[1] * o, q[1] + d[0] * o); let g = (h(9.0) - h(-9.0)) / 18.0; Step { p: q, d, up: g, steep: 0.0, bare: p[i].1 } }).collect();
            // which side is uphill holds for a stretch, not for a step
            let g: Vec<f32> = s.iter().map(|q| q.up).collect(); for i in 0..=n { let (a, b) = (i.saturating_sub(5), (i + 6).min(n + 1)); let v = g[a..b].iter().sum::<f32>() / (b - a) as f32; s[i].up = if v >= 0.0 { 1.0 } else { -1.0 }; s[i].steep = v.abs(); }
            let id = t.lines.len() as u32; for i in 0..n { let c = [(s[i].p[0] + s[i + 1].p[0]) / 2.0, (s[i].p[1] + s[i + 1].p[1]) / 2.0]; t.by.entry(((c[0] / CELL).floor() as i32, (c[1] / CELL).floor() as i32)).or_default().push((id, i as u32)); } t.lines.push(s); }
        t
    }
    /// Opens the view: few trees below the track, pines rather than oaks beside it.
    pub fn open(&self, w: &mut Woods) { for l in &self.lines { for q in l { if !q.bare { continue; } for k in -3..=8 { let o = k as f32 * 3.0; let p = [q.p[0] + q.d[1] * q.up * o, q.p[1] - q.d[0] * q.up * o]; w.thin(p[0], p[1], if o.abs() < 4.0 { 0.0 } else if o > 0.0 && q.steep > 0.1 { 0.16 } else { 0.55 }); } } } }
    /// Whether a tree of the city's own lists stands in the way or in the view.
    pub fn blocks(&self, key: Key, x: f32, z: f32) -> bool { self.by.get(&key).into_iter().flatten().any(|(l, i)| { let q = self.lines[*l as usize][*i as usize]; let (dx, dz) = (x - q.p[0], z - q.p[1]); if !q.bare || dx.hypot(dz) > 24.0 { return false; } let along = dx * q.d[0] + dz * q.d[1]; let side = (-dx * q.d[1] + dz * q.d[0]) * q.up; along.abs() < 2.5 && (side.abs() < 4.2 || side < 0.0 && side > -22.0 && q.steep > 0.1 && hash((x * 3.0) as i32, (z * 3.0) as i32) > 0.2) }) }
    pub fn lay(&self, c: &Ctx, key: Key, m: &mut Maker, out: &mut Built) {
        let wood = |k: f32| rgba([0.20 + 0.07 * k, 0.135 + 0.05 * k, 0.075 + 0.03 * k], 1.0); let high = |p: [f32; 2]| c.land.height(p[0], p[1]);
        for (l, i) in self.by.get(&key).into_iter().flatten() { let i = *i as usize; let line = &self.lines[*l as usize]; let (a, b) = (line[i], line[i + 1]); if !a.bare || !b.bare { continue; } let at = |q: &Step, o: f32| [q.p[0] - q.d[1] * q.up * o, q.p[1] + q.d[0] * q.up * o]; let r = |k: i32| hash(*l as i32 * 7919 + i as i32, k); let flip = a.up != b.up;
            let band = |m: &mut Maker, o0: f32, o1: f32, up: f32, mat: u32, col: u32| { let (p, q, s, t) = if flip { let f = |q: &Step, o: f32| [q.p[0] - q.d[1] * o, q.p[1] + q.d[0] * o]; (f(&a, o0), f(&b, o0), f(&b, o1), f(&a, o1)) } else { (at(&a, o0), at(&b, o0), at(&b, o1), at(&a, o1)) }; m.drape([p, q, s], up, mat, col); m.drape([p, s, t], up, mat, col); };
            let g = KERB + 0.02; let n = 14; for k in 0..n { let o = |k: i32| -HALF + 2.0 * HALF * k as f32 / n as f32; let x = (o(k) + o(k + 1)) / 2.0; let bell = |m: f32, w: f32| (-((x - m) / w).powi(2)).exp(); let rut = (bell(-1.05, 0.42) + bell(1.0, 0.42)).min(1.0); let rim = (x.abs() / HALF).powi(4); let q = 0.93 + 0.10 * rut - 0.20 * rim + 0.05 * (hash(k + *l as i32, i as i32 / 3) - 0.5); band(m, o(k), o(k + 1), g, EARTH, rgba([0.375 * q, 0.285 * q * (1.0 - 0.02 * rim), 0.170 * q * (1.0 - 0.08 * rim)], 1.0)); }
            if a.steep > 0.08 && !flip { band(m, HALF, HALF + 0.45, KERB + 0.022, ROCK, rgba([0.24, 0.215, 0.18], 1.0)); }
            // the bank: rock and earth where the track was cut out of the hill
            if a.steep > 0.13 && b.steep > 0.13 && !flip { let h = |q: &Step, k: usize| (q.steep * 4.6).clamp(0.5, 2.3) * (0.65 + 0.55 * hash(*l as i32 * 31 + k as i32 / 2, 5)); let rows = |q: &Step, k: usize| -> Vec<[f32; 3]> { let t = h(q, k); [(0.5f32, 0.0f32), (0.72, 0.45), (0.95, 0.86), (1.5, 1.02), (2.9, 0.0)].iter().enumerate().map(|(j, (o, y))| { let o = HALF + o + (hash(*l as i32 * 97 + k as i32, 20 + j as i32) - 0.5) * if j > 0 && j < 4 { 0.36 } else { 0.0 }; let p = at(q, o); let f = high(at(q, HALF + 0.5)); [p[0], if j == 4 { high(p) - 0.05 } else { (f + 0.1 + t * y).max(if j == 0 { f32::MIN } else { high(p) + 0.03 }) }, p[1]] }).collect() }; let (p, q) = (rows(&a, i), rows(&b, i + 1));
                for j in 0..4 { let f = [p[j], q[j], q[j + 1], p[j + 1]].map(Vec3::from); let n = (f[2] - f[0]).cross(f[3] - f[1]); let n = if n.y < 0.0 { -n } else { n }.normalize_or(Vec3::Y); let shade = 0.8 + 0.35 * r(30 + j as i32); let col = if j == 3 { [0.15, 0.135, 0.06] } else if r(7) < 0.35 { [0.33, 0.30, 0.255] } else { [0.38, 0.265, 0.155] }.map(|v| v * shade); let o = m.v.len() as u32; for v in f { m.v.push(V { pos: [v.x - m.ox, v.y, v.z - m.oz], nm: nm(n.to_array(), ROCK), col: rgba(col, 1.0), uv: 0 }); } m.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); }
                if h(&a, i) > 0.8 { let (s, t) = (at(&a, HALF + 0.75), at(&b, HALF + 0.75)); out.solid.push([s[0], s[1], t[0], t[1]]); } }
            // the fence, over the drop
            let run = (i / 26) as i32; if a.steep > 0.16 && !flip && hash(*l as i32 * 13 + run, 3) < 0.62 && i % 26 != 25 { let (s, t) = (at(&a, -HALF - 0.45), at(&b, -HALF - 0.45)); for y in [0.52f32, 0.98] { m.strip(&[s, t], y, y + 0.11, 0, wood(r(8))); m.strip(&[t, s], y, y + 0.11, 0, wood(r(9))); } let y = high(s); block(m, s[0], s[1], a.d, 0.055, 0.055, y - 0.2, y + 1.18, wood(r(10))); if i % 26 == 24 { let y = high(t); block(m, t[0], t[1], b.d, 0.055, 0.055, y - 0.2, y + 1.18, wood(r(10))); } out.solid.push([s[0], s[1], t[0], t[1]]); }
            // somewhere to sit and look
            let mut put = |name: &str, o: f32, yaw: f32| { let p = at(&a, o); if let Some(k) = c.names.of(name) { out.puts.push(Put { model: k, inst: Inst { pos: [p[0], high(p) + KERB, p[1]], yaw, sx: 1.0, sy: 1.0, tint: !0, phase: r(12) } }); } }; let along = a.d[0].atan2(-a.d[1]); let down = along - a.up * std::f32::consts::FRAC_PI_2;
            if i % 58 == 20 { put("banc_fusta", HALF - 0.45, down); } if i % 116 == 24 { put("paperera", HALF - 0.4, down); }
            if i % 167 == 0 { let p = at(&a, HALF - 0.1); let y = high(p); block(m, p[0], p[1], a.d, 0.09, 0.09, y, y + 1.05, wood(0.2)); block(m, p[0], p[1], a.d, 0.095, 0.095, y + 0.85, y + 0.96, rgba([0.55, 0.42, 0.04], 1.0)); }
        }
    }
}
impl Game {
    /// Those who run, walk and ride on the tracks: more of them early, in the evening and on days off.
    pub fn draw_trail(&self, view: &View, crowd: &mut Crowd, eye: Vec3) {
        let t = self.clock.t; let h = self.clock.hour(); let free = matches!(crate::clock::weekday(self.clock.today()), 0 | 6); let bell = |m: f32, w: f32| (-((h - m) / w).powi(2)).exp(); let busy = (if free { 1.5 * bell(10.8, 2.6) + 0.8 * bell(18.0, 2.0) } else { 0.6 * bell(8.0, 1.5) + 0.25 * bell(12.5, 3.0) + 1.0 * bell(19.0, 1.7) } + 0.03) * if self.rain > 0.3 { 0.2 } else { 1.0 };
        for (n, l) in self.trails.lines.iter().enumerate() { let long = (l.len() - 1) as f32 * EACH; if long < 200.0 { continue; } let many = (long / 24.0) as i32; for k in 0..many { let r = |q: i32| hash(k + n as i32 * 1009, q); if r(1) > busy { continue; } let kind = (r(2) * 10.0) as i32; let v = match kind { 0..=3 => 2.5 + r(3), 4..=6 => 1.1 + 0.4 * r(3), _ => 4.0 + 2.5 * r(3) } as f64; let back = r(4) < 0.5; let m = (r(5) as f64 * long as f64 + v * t).rem_euclid(long as f64) as f32; let m = if back { long - m } else { m }; let i = ((m / EACH) as usize).min(l.len() - 2); let (a, b) = (l[i], l[i + 1]); if (a.p[0] - eye.x).hypot(a.p[1] - eye.z) > 260.0 { continue; }
                let u = m / EACH - i as f32; let s = if back { -1.0 } else { 1.0 }; let d = [(a.d[0] + (b.d[0] - a.d[0]) * u) * s, (a.d[1] + (b.d[1] - a.d[1]) * u) * s]; let o = 0.5 + 0.9 * r(6); let (x, z) = (a.p[0] + (b.p[0] - a.p[0]) * u - d[1] * o, a.p[1] + (b.p[1] - a.p[1]) * u + d[0] * o); let p = Vec3::new(x, self.land.height(x, z) + KERB, z); let e = p.distance(eye); let yaw = d[0].atan2(-d[1]); if !view.ball(p - eye + Vec3::Y, 1.4) { continue; }
                let mut tint = !0; let mesh = if kind > 6 { let id = k * 13 + n as i32 * 1009; let l = self.riders.shapes(crate::riders::CITY, id, if back { -m } else { m }, false, rgba(crate::models::hex(crate::cell::BODY[(r(9) * 19.9) as usize]), 0.0)); for (m, tint) in l { let q = Inst { pos: p.to_array(), yaw, sx: 1.0, sy: 1.0, tint, phase: 0.5 }; let m = m[(e > 24.0) as usize]; crowd.seen[0][m].push(q); if e < 90.0 { crowd.seen[2][m].push(q); } } continue; } else { let (who, look) = if kind < 4 { let l: Vec<usize> = (0..self.cast.len()).filter(|k| self.cast[*k].starts_with("runner")).collect(); (l[(r(7) * l.len() as f32 * 0.999) as usize], crate::dress::look(crate::dress::Style::Plain, r(8))) } else { crate::dress::guest(&self.cast, k * 7 + n as i32 * 1009, false) }; tint = crate::dress::tint(who, look); let f = &self.people[who]; let ph = (m / if kind < 4 { 2.1 } else { 1.45 }).fract(); let ph = if back { 1.0 - ph } else { ph }; crate::dress::form(f, Some(ph), None, e > 24.0) }; let lift = if kind < 4 { (m * 3.0).sin().abs() * 0.05 } else { 0.0 };
                let q = Inst { pos: [p.x, p.y + lift, p.z], yaw, sx: 1.0, sy: 1.0, tint, phase: 0.5 }; crowd.seen[0][mesh].push(q); if e < 90.0 { crowd.seen[2][mesh].push(q); } } }
    }
}
