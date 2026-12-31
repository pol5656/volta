// The stairs of the streets: 4095 lines of public/data/streets.json (`steps`), © OpenStreetMap contributors. The land knows a height every 8 m and nothing of steps, so each stair is laid
// over the slope it stands on: flat treads a hand apart, never under the ground, with landings where the hill rests. The data give the line alone; the width is what is free on both sides.
use crate::cell::{block, surface, Built, Ctx, Maker};
use crate::models::{nm, rgba, V};
use crate::pack::{Lines, Pack};
use crate::world::{Key, CELL, KERB};
use std::collections::HashMap;

const STONE: u32 = 18; const RISER: f32 = 0.165; const GO: f32 = 0.27; const EACH: f32 = 0.05;
/// A stair that climbs less than this on our land is left out: the ground there does not know what it leads to.
const LEAST: f32 = 0.3; const NARROW: f32 = 0.45; const WIDE: f32 = 2.4; const RAILED: f32 = 1.2;
/// The lines, and which cells each of them may reach.
pub struct Stairs { lines: Lines, by: HashMap<Key, Vec<u32>> }
/// A tread to stand on: its corners (lower edge first), the height one comes from and its own.
#[derive(Clone, Copy)] pub struct Tread { pub q: [[f32; 2]; 4], pub from: f32, pub top: f32 }
impl Tread {
    /// The height under a foot here. The first part of a tread leads up from the one before, as at the metro.
    pub fn over(&self, x: f32, z: f32) -> Option<f32> {
        if !crate::cell::inside(&self.q, x, z) { return None; } let mid = |a: [f32; 2], b: [f32; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; let (a, b) = (mid(self.q[0], self.q[1]), mid(self.q[2], self.q[3]));
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]); let l = dx.hypot(dz).max(1e-3); let s = ((x - a[0]) * dx + (z - a[1]) * dz) / l; Some(self.from + (self.top - self.from) * (s / (l * 0.4).min(0.14)).clamp(0.0, 1.0))
    }
    pub fn bounds(&self) -> [f32; 4] { self.q.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]) }
}
/// A line one can walk along: its points and how far along each lies.
struct Way { p: Vec<[f32; 2]>, s: Vec<f32>, /** over how many metres to each side a bend is evened out */ turn: f32 }
impl Way {
    fn new(l: Vec<[f32; 2]>) -> Way { let mut w = Way { p: Vec::new(), s: Vec::new(), turn: 0.5 }; for q in l { match w.p.last() { None => { w.p.push(q); w.s.push(0.0); } Some(a) => { let d = (q[0] - a[0]).hypot(q[1] - a[1]); if d > 0.05 { let s = w.s[w.s.len() - 1] + d; w.p.push(q); w.s.push(s); } } } } w }
    fn long(&self) -> f32 { self.s.last().copied().unwrap_or(0.0) }
    fn at(&self, s: f32) -> [f32; 2] { let k = self.s.partition_point(|v| *v < s).clamp(1, self.p.len() - 1); let (a, b) = (self.p[k - 1], self.p[k]); let t = ((s - self.s[k - 1]) / (self.s[k] - self.s[k - 1])).clamp(0.0, 1.0); [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
    /// Which way it goes, evened out round a bend.
    fn dir(&self, s: f32) -> [f32; 2] { let (a, b) = (self.at((s - self.turn).max(0.0)), self.at((s + self.turn).min(self.long()))); let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-3); [(b[0] - a[0]) / l, (b[1] - a[1]) / l] }
    /// A point beside it, o metres to the right; on the inside of a bend no further than where the treads meet.
    fn side(&self, s: f32, o: f32) -> [f32; 2] {
        let (p, d) = (self.at(s), self.dir(s)); let w = 0.15f32.min(self.turn); let (a, b) = (self.dir((s - w).max(0.0)), self.dir((s + w).min(self.long()))); let bend = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]) / (2.0 * w);
        let o = if bend * o > 0.0 { o.signum() * o.abs().min(0.9 / bend.abs()) } else { o }; [p[0] - d[1] * o, p[1] + d[0] * o]
    }
}
/// A line cut where it turns back on itself: a stair there is two stairs.
fn split(l: Vec<[f32; 2]>) -> Vec<Vec<[f32; 2]>> {
    let l: Vec<[f32; 2]> = Way::new(l).p; let mut out = vec![Vec::new()]; for (i, p) in l.iter().enumerate() { out.last_mut().unwrap().push(*p); if i == 0 || i + 1 == l.len() { continue; } let (a, b) = ([p[0] - l[i - 1][0], p[1] - l[i - 1][1]], [l[i + 1][0] - p[0], l[i + 1][1] - p[1]]); if (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).abs() > 1.75 { out.push(vec![*p]); } } out
}
/// The treads over a slope, from its height every EACH metres: (from, to, height). None is under the ground, and the last is level with it.
fn treads(g: &[f32]) -> Vec<(usize, usize, f32)> {
    let n = g.len(); let (a, b) = (g[0], g[n - 1]); let (low, rise) = (a.min(b), (a - b).abs()); if rise < LEAST { return Vec::new(); }
    // how steep the steeper parts are says how high a riser must be to leave room for a foot
    let w = (1.0 / EACH) as usize; let mut steep: Vec<f32> = (w..n).map(|i| (g[i] - g[i - w]).abs() / (w as f32 * EACH)).collect(); steep.sort_by(f32::total_cmp); let steep = steep.get(steep.len() * 8 / 10).copied().unwrap_or(rise / (n as f32 * EACH));
    let r = rise / (rise / RISER.max(steep * GO).min(0.21)).round().max(1.0); let level = |v: f32| ((v - low) / r - 0.03).ceil() as i32;
    let mut out: Vec<(usize, usize, f32)> = Vec::new(); let mut i = 0; while i < n { let k = level(g[i]); let mut j = i + 1; while j < n && level(g[j]) == k { j += 1; } out.push((i, j.min(n - 1), low + k as f32 * r)); i = j; }
    out.retain(|t| t.1 > t.0); out
}
impl Stairs {
    pub fn load(dir: &str) -> Result<Stairs, String> {
        let lines = Pack::read(&format!("{dir}/streets.json"))?.lines("steps"); let mut by: HashMap<Key, Vec<u32>> = HashMap::new(); let f = |v: f32| (v / CELL).floor() as i32;
        for i in 0..lines.len() { let l = lines.of(i); let b = l.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]); if l.len() < 2 { continue; } for x in f(b[0] - WIDE)..=f(b[2] + WIDE) { for z in f(b[1] - WIDE)..=f(b[3] + WIDE) { by.entry((x, z)).or_default().push(i as u32); } } }
        Ok(Stairs { lines, by })
    }
    /// Builds the treads whose middle lies in this cell. shut: where a house or a landmark stands; those bring their own.
    pub fn lay(&self, c: &Ctx, key: Key, m: &mut Maker, out: &mut Built, shut: impl Fn(f32, f32) -> bool) {
        let high = |p: [f32; 2]| c.land.height(p[0], p[1]); let (tread, front, side) = (rgba([0.43, 0.41, 0.37], 1.0), rgba([0.27, 0.255, 0.23], 1.0), rgba([0.33, 0.31, 0.275], 1.0));
        for (l, off, all) in self.by.get(&key).into_iter().flatten().flat_map(|i| { let all = Way::new(self.lines.of(*i as usize)); let mut off = 0.0; let dots: std::rc::Rc<Vec<(f32, [f32; 2])>> = std::rc::Rc::new(if all.p.len() < 2 { Vec::new() } else { (0..=(all.long() / 0.3) as usize).map(|k| (k as f32 * 0.3, all.at(k as f32 * 0.3))).collect() }); split(all.p).into_iter().map(|l| { let o = off; off += Way::new(l.clone()).long(); (l, o, dots.clone()) }).collect::<Vec<_>>() }) {
            let mut w = Way::new(l); let long = w.long(); if long < 0.5 || w.p.len() < 2 { continue; } let some = (long.ceil() as usize).max(3);
            let spots: Vec<f32> = (0..some).map(|k| long * (k as f32 + 0.5) / some as f32).collect();
            let barred = |p: [f32; 2]| shut(p[0], p[1]) || c.wells.iter().any(|q| q.takes(p[0], p[1], 0.3)) || c.land.low.cut(p[0], p[1], 0.4);
            if spots.iter().filter(|s| barred(w.at(**s))).count() * 10 > some * 3 { continue; }
            // as wide as the path it lies on, and never into a wall or the next flight of its own
            let mut free: Vec<f32> = spots.iter().map(|&s| { let p = w.at(s); let on = surface(&out.rasters, p[0], p[1]); let mut o = 0.45; while o < WIDE && [-1.0, 1.0].iter().all(|k| { let q = w.side(s, (o + 0.25) * k); !barred(q) && !all.iter().any(|(t, a)| (t - s - off).abs() > 3.0 * (o + 0.25) && (a[0] - q[0]).hypot(a[1] - q[1]) < o + 0.25) && (on <= 0 || surface(&out.rasters, q[0], q[1]) == on) }) { o += 0.25; } o }).collect(); free.sort_by(f32::total_cmp); let half = free[free.len() / 4].clamp(NARROW, WIDE); w.turn = half.max(0.5); let w = w;
            let n = (long / EACH).ceil() as usize; let s = |k: usize| long * k as f32 / n as f32;
            let g: Vec<f32> = (0..=n).map(|k| [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().map(|o| high(w.side(s(k), o * half))).fold(f32::MIN, f32::max) + KERB + 0.02).collect();
            let rows = treads(&g); if rows.is_empty() { continue; } let climb = (g[0] - g[n]).abs();
            let mine = |a: usize, b: usize| { let p = w.at((s(a) + s(b)) / 2.0); ((p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32) == key };
            let mut face = |f: [([f32; 2], f32); 4], n: [f32; 3], col: u32| { let o = m.v.len() as u32; for (p, y) in f { m.v.push(V { pos: [p[0] - m.ox, y, p[1] - m.oz], nm: nm(n, STONE), col, uv: 0 }); } m.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); };
            for (k, &(a, b, y)) in rows.iter().enumerate() {
                if !mine(a, b) { continue; } let before = if k > 0 { rows[k - 1].2 } else { high(w.at(0.0)) }; let after = rows.get(k + 1).map_or(high(w.at(long)), |r| r.2);
                // a landing that turns is laid in pieces
                let mut cut = vec![s(a)]; let parts = ((s(b) - s(a)) / 0.6).ceil().max(1.0) as usize; for q in 1..=parts { cut.push(s(a) + (s(b) - s(a)) * q as f32 / parts as f32); }
                for (j, q) in cut.windows(2).enumerate() { let e = [w.side(q[0], -half), w.side(q[0], half), w.side(q[1], half), w.side(q[1], -half)]; face(e.map(|p| (p, y)), [0.0, 1.0, 0.0], tread);
                    for (p, q, k) in [(e[0], e[3], -1.0f32), (e[1], e[2], 1.0)] { let d = w.dir(s(a)); face([(p, y), (q, y), (q, high(q) - 0.15), (p, high(p) - 0.15)], [-d[1] * k, 0.0, d[0] * k], side); }
                    let (first, last) = (j == 0 && before < y, j + 2 == cut.len() && after < y); let (r, from) = if last && !first { ([e[2], e[3], e[0], e[1]], after) } else if first { (e, before) } else { (e, y) }; out.stairs.push(Tread { q: r, from: from.max(y - 0.25), top: y }); }
                for (at, low, way) in [(s(a), before, -1.0f32), (s(b), after, 1.0)] { if low >= y - 0.01 { continue; } let (p, q, d) = (w.side(at, -half), w.side(at, half), w.dir(at)); let end = at < 0.01 || at > long - 0.01; let foot = |e: [f32; 2]| if end { high(e) - 0.1 } else { low }; face([(p, y), (q, y), (q, foot(q)), (p, foot(p))], [d[0] * way, 0.0, d[1] * way], front); }
            }
            // a rail to hold where it climbs far, on both sides where it is wide
            if climb < RAILED { continue; } let top = |v: f32| { let k = ((v / long * n as f32) as usize).min(n); rows.iter().rev().find(|r| r.0 <= k).map_or(g[k], |r| r.2) }; let posts = (long / 1.6).ceil() as usize;
            for o in if half > 1.5 { &[-1.0f32, 1.0][..] } else { &[1.0] } { let o = o * (half - 0.08); let at = |k: usize| { let v = 0.1 + (long - 0.2) * k as f32 / posts as f32; (w.side(v, o), top(v), w.dir(v)) };
                for k in 0..posts { let ((p, y, d), (q, z, t)) = (at(k), at(k + 1)); if d[0] * t[0] + d[1] * t[1] < 0.8 { continue; } let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]; if ((mid[0] / CELL).floor() as i32, (mid[1] / CELL).floor() as i32) != key || barred(mid) { continue; }
                    rail(m, (p, y), (q, z), k + 1 == posts); } }
        }
        // nothing else stands on a stair: neither trees nor lamps nor benches
        let mut at: HashMap<(i32, i32), Vec<Tread>> = HashMap::new(); for t in &out.stairs { for k in reach(t) { at.entry(k).or_default().push(*t); } }
        let on = |x: f32, z: f32| at.get(&((x / 8.0).floor() as i32, (z / 8.0).floor() as i32)).into_iter().flatten().any(|t| t.over(x, z).is_some()); if at.is_empty() { return; }
        out.puts.retain(|p| !on(p.inst.pos[0], p.inst.pos[2])); out.posts.retain(|p| !on(p[0], p[1])); out.lamps.retain(|p| !on(p[0], p[2]));
    }
}
/// A post and the bar to the next one; last: that one's post too.
pub fn rail(m: &mut Maker, (p, y): ([f32; 2], f32), (q, z): ([f32; 2], f32), last: bool) {
    let iron = rgba([0.05, 0.055, 0.055], 1.0); let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-3); let d = [(q[0] - p[0]) / l, (q[1] - p[1]) / l]; block(m, p[0], p[1], d, 0.018, 0.018, y, y + 0.92, iron); if last { block(m, q[0], q[1], d, 0.018, 0.018, z, z + 0.92, iron); }
    let n = [-d[1] * 0.025, d[0] * 0.025]; let e = m.v.len() as u32; for (a, h) in [(p, y), (q, z)] { for (k, u) in [(-1.0f32, 0.90f32), (1.0, 0.90), (1.0, 0.95), (-1.0, 0.95)] { m.v.push(V { pos: [a[0] + n[0] * k - m.ox, h + u, a[1] + n[1] * k - m.oz], nm: nm([-d[1] * k * 0.7, if u > 0.92 { 0.7 } else { -0.7 }, d[0] * k * 0.7], 1), col: iron, uv: 0 }); } }
    for k in 0..4u32 { let (a, b) = (e + k, e + (k + 1) % 4); m.i.extend([a, b, b + 4, a, b + 4, a + 4]); }
}
/// The squares of 8 m a tread touches.
pub fn reach(t: &Tread) -> Vec<(i32, i32)> { let b = t.bounds(); let f = |v: f32| (v / 8.0).floor() as i32; (f(b[0])..=f(b[2])).flat_map(|i| (f(b[1])..=f(b[3])).map(move |j| (i, j))).collect() }
#[cfg(test)]
mod tests {
    /// Every stair of the city, laid without the houses: how many climb, and that none has a riser nobody could take.
    #[test]
    fn every_stair_can_be_climbed() {
        let dir = format!("{}/../public/data", env!("CARGO_MANIFEST_DIR")); let mut land = crate::world::Land::load(&format!("{dir}/land.json")).unwrap(); land.even(&format!("{}/data/ground.json", env!("CARGO_MANIFEST_DIR"))).unwrap(); let s = super::Stairs::load(&dir).unwrap();
        let (mut climb, mut flat, mut n, mut high) = (0, 0, 0, 0.0f32); for i in 0..s.lines.len() { for l in super::split(s.lines.of(i)) { let w = super::Way::new(l); if w.long() < 0.5 { continue; } let m = (w.long() / super::EACH).ceil() as usize; let g: Vec<f32> = (0..=m).map(|k| { let p = w.at(w.long() * k as f32 / m as f32); land.height(p[0], p[1]) }).collect(); let t = super::treads(&g); if t.is_empty() { flat += 1; continue; } climb += 1; n += t.len(); high = t.windows(2).fold(high, |v, q| v.max((q[0].2 - q[1].2).abs())); } }
        println!("{climb} flights, {n} treads, {flat} flat ones left out, highest riser {high:.2} m"); assert!(climb > 2000 && high < 0.5);
    }
    /// Whatever the slope: no tread under the ground, no riser too high to climb, and the top level with the street.
    #[test]
    fn treads_follow_the_hill() {
        let hills: [&dyn Fn(f32) -> f32; 4] = [&|s| s * 0.5, &|s| 20.0 - s * 0.3, &|s| if s < 4.0 { s * 0.4 } else if s < 8.0 { 1.6 } else { 1.6 + (s - 8.0) * 0.2 }, &|s| s * 0.03];
        for h in hills { let g: Vec<f32> = (0..=400).map(|k| h(k as f32 * super::EACH)).collect(); let t = super::treads(&g); assert!(!t.is_empty());
            for (a, b, y) in &t { assert!((*a..*b).all(|k| g[k] <= y + 0.01)); } for w in t.windows(2) { assert!((w[0].2 - w[1].2).abs() < 0.22, "{:?}", w); assert_eq!(w[0].1, w[1].0); }
            let (first, last) = (t[0].2, t[t.len() - 1].2); assert!((if g[400] > g[0] { last - g[400] } else { first - g[0] }).abs() < 0.02); }
        assert!(super::treads(&[5.0; 100]).is_empty());
    }
}
