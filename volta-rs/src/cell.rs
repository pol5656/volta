// One cell of 512 m, built away from the game's own thread: its ground laid over the hills, its houses, and what stands in the
// street. Follows src/ground.js, src/buildings.js, src/props.js, src/parking.js and src/road/paint.js.
use crate::models::{hex, nm, rgba, Inst, V};
use crate::pack::{b64, Pack};
use crate::world::{cell_of, hash, Key, Land, Net, CELL, KERB, WATER};
use bytemuck::{Pod, Zeroable};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// A corner of a wall. uv: metres along the front and above its foot; size: the whole front. par: seed 16 bits, storeys 8, bays 8. col.a: flags.
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)]
pub struct W { pub pos: [f32; 3], pub nm: u32, pub uv: [f32; 2], pub size: [f32; 2], pub col: u32, pub par: u32 }
pub const STREET: u32 = 16; pub const SHOP: u32 = 32; pub const RAIL: u32 = 64; pub const BLIND: u32 = 128;

pub struct Put { pub model: u16, pub inst: Inst }
pub struct Built {
    pub key: Key, pub ground: (Vec<V>, Vec<u32>), pub walls: (Vec<W>, Vec<u32>), /// what the ground and the houses are made of, for the rays
    pub facts: [Vec<u32>; 2], /** boxes round the ground and the walls, for cards without circuits for rays */ pub trees: [crate::bvh::Solid; 2], /// how many of the wall indices are balconies, at the end
    pub fine: u32, /** the skin over the crowns of the woods */ pub skin: (Vec<V>, Vec<u32>), pub y: [f32; 2], pub puts: Vec<Put>, pub solid: Vec<[f32; 4]>, pub posts: Vec<[f32; 3]>, /** the houses that stand on the ground: outline, then yards */ pub homes: Vec<Vec<Vec<[f32; 2]>>>, pub rasters: Vec<(Key, Vec<i8>)>, pub lamps: Vec<[f32; 3]>, /** places to lean on the rail of a balcony: where the feet go, and which way they look */ pub rails: Vec<[f32; 4]>, /** flower pots, hung on the outside of the rail */ pub pots: Vec<[f32; 4]>, /** railings to tie lights to: where, which way, half their width */ pub ties: Vec<[f32; 5]>,
    /// roofs a bird can stand on (height, outline), and shop fronts that can carry a name (middle of the board, outward, width)
    pub roofs: Vec<(f32, Vec<[f32; 2]>)>, pub fronts: Vec<([f32; 3], [f32; 2], f32)>,
    /// the treads of the stairs in the street
    pub stairs: Vec<crate::steps::Tread>,
}
/// The names of the models a cell may ask for, in the order of Put::model.
pub struct Names { pub list: Vec<String>, by: HashMap<String, u16> }
impl Names {
    pub fn new(list: Vec<String>) -> Names { let by = list.iter().enumerate().map(|(i, n)| (n.clone(), i as u16)).collect(); Names { list, by } }
    pub fn of(&self, n: &str) -> Option<u16> { self.by.get(n).copied() }
}
pub struct Ctx { pub dir: String, pub net: std::sync::Arc<Net>, pub land: std::sync::Arc<Land>, pub hidden: HashMap<String, HashSet<u32>>, pub extra: HashMap<String, Value>, pub tram: Value, /** the ways down to the metro */ pub wells: Vec<crate::metro::Well>, pub trails: std::sync::Arc<crate::trail::Trails>, pub stairs: crate::steps::Stairs, /** the outlines of the landmarks */ pub halls: Vec<([f32; 4], Vec<[f32; 2]>)>, pub names: Names, pub woods: std::sync::Arc<crate::wood::Woods>, pub trees: Vec<String>, pub plants: Vec<Option<String>>, pub flora: crate::flora::Flora, /** the ground each model covers: from where to where to its right, from where to where behind it, and how high it is */ pub foot: Vec<[f32; 5]> }

const ASPHALT: u32 = 13; const PANOT: u32 = 14; const GRASS: u32 = 15; const GRAVEL: u32 = 16; const SAND: u32 = 17; const STONE: u32 = 18; const PAINT: u32 = 19; const SOIL: u32 = 20; const ROOF: u32 = 21; const POOL: u32 = 8;
pub const CARS: [(&str, u32, f32, f32); 7] = [("car_hatch", 22, 4.15, 0.9), ("car_suv", 18, 4.5, 0.94), ("car_saloon", 11, 4.7, 0.93), ("white_van", 8, 5.55, 1.02), ("taxi_bcn", 4, 4.65, 0.92), ("car_small", 17, 3.85, 0.88), ("car_electric", 12, 4.7, 0.94)];
pub const BODY: [u32; 20] = [0x0d0e11, 0x0d0e11, 0x15171b, 0x3d4248, 0x565b61, 0x7a8086, 0xa9aeb2, 0xa9aeb2, 0xe6e7e5, 0xe6e7e5, 0xf0f0ee, 0x18243c, 0x1d2f52, 0x24303a, 0x6d1218, 0x8c1c1e, 0x1f3a31, 0x4a5a66, 0xb9a988, 0x2f6a8a];
const PAL: [&[u32]; 9] = [
    &[0xa58c62, 0x98805a, 0x8f7a5c, 0xab946c], &[0x9c5a3e, 0x8f5038, 0xa86848, 0x96563f, 0x855040], &[0xdccdaa, 0xd3c09a, 0xc9b48a, 0xc9a56b, 0xcfc4ae, 0xc39a7c, 0xd6cdb9, 0xb9b4a0],
    &[0xb7a184, 0xab967a, 0xc2ae90, 0x9f8c72], &[0x6f8894, 0x7d9096, 0x5e7884, 0x8a979a, 0x566b78], &[0xa5a198, 0x99958c, 0xb0aca2], &[0xc9bea6, 0xc2b69d, 0xd0c6b0], &[0xc3c8cb, 0xaeb4b8], &[0x7f8b8c]];

pub fn inside(ring: &[[f32; 2]], x: f32, z: f32) -> bool {
    let (mut c, mut j) = (false, ring.len() - 1);
    for i in 0..ring.len() { let (a, b) = (ring[i], ring[j]); if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] { c = !c; } j = i; }
    c
}
fn area(ring: &[[f32; 2]]) -> f32 { let n = ring.len(); (0..n).map(|i| { let (a, b) = (ring[i], ring[(i + 1) % n]); a[0] * b[1] - b[0] * a[1] }).sum::<f32>() / 2.0 }

pub struct Maker<'a> { woods: &'a crate::wood::Woods, holes: Vec<[[f32; 2]; 4]>, pub land: &'a Land, pub ox: f32, pub oz: f32, pub v: Vec<V>, pub i: Vec<u32>, weld: HashMap<(i32, i32, i32, u32), u32> }
impl Maker<'_> {
    fn corner(&mut self, p: [f32; 2], up: f32, mat: u32, col: u32) -> u32 {
        let k = ((p[0] * 200.0).round() as i32, (p[1] * 200.0).round() as i32, (up * 1000.0) as i32, mat ^ col << 5);
        if let Some(&i) = self.weld.get(&k) { return i; }
        // grass under trees is needles, leaves and bare earth
        let col = if mat == GRASS { let (g, t) = self.woods.floor(p[0], p[1]); let q = match g { 1 => [0.95, 0.0, t], 2 => [0.45, 0.5, t], 3 => [0.0, 0.9, 0.0], 5 | 6 => [0.2, 0.8, 0.0], _ => [0.0; 3] }; rgba(q, 1.0) } else { col };
        let i = self.v.len() as u32;
        self.v.push(V { pos: [p[0] - self.ox, self.land.height(p[0], p[1]) + up, p[1] - self.oz], nm: nm(self.land.normal(p[0], p[1]), mat), col, uv: 0 });
        self.weld.insert(k, i);
        i
    }
    fn fan(&mut self, q: &[[f32; 2]], up: f32, mat: u32, col: u32) {
        if q.len() < 3 { return; }
        let id: Vec<u32> = q.iter().map(|p| self.corner(*p, up, mat, col)).collect();
        for k in 1..id.len() - 1 { if id[0] != id[k] && id[k] != id[k + 1] && id[0] != id[k + 1] { self.i.extend([id[0], id[k], id[k + 1]]); } }
    }
    /// Lays a flat triangle over the hills, cut where the land bends, so that it touches the ground everywhere.
    /// Where a road lies open below, the ground is cut away.
    pub fn drape(&mut self, t: [[f32; 2]; 3], up: f32, mat: u32, col: u32) {
        let near: Vec<[[f32; 2]; 4]> = self.holes.iter().filter(|q| !apart(&t, *q)).copied().collect(); if near.is_empty() { return self.lay(t, up, mat, col); }
        for p in pierce(t.to_vec(), &near) { for k in 1..p.len() - 1 { self.lay([p[0], p[k], p[k + 1]], up, mat, col); } }
    }
    fn lay(&mut self, t: [[f32; 2]; 3], up: f32, mat: u32, col: u32) {
        let (l, s) = (self.land, self.land.step);
        let f = |k: usize| { let (a, b, c) = (t[0][k], t[1][k], t[2][k]); (a.min(b).min(c), a.max(b).max(c)) };
        let ((x0, x1), (z0, z1)) = (f(0), f(1));
        let (i0, i1, j0, j1) = (((x0 - l.x0) / s).floor() as i32, ((x1 - l.x0) / s).floor() as i32, ((z0 - l.z0) / s).floor() as i32, ((z1 - l.z0) / s).floor() as i32);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for j in j0..=j1 + 1 { for i in i0..=i1 + 1 { let h = l.node(i, j); lo = lo.min(h); hi = hi.max(h); } }
        if hi - lo < 0.02 { return self.fan(&t, up, mat, col); }
        for j in j0..=j1 { let gz = l.z0 + j as f32 * s;
            let row = clip(&clip(&t, |p| p[1] - gz), |p| gz + s - p[1]);
            if row.len() < 3 { continue; }
            for i in i0..=i1 { let gx = l.x0 + i as f32 * s;
                let q = clip(&clip(&row, |p| p[0] - gx), |p| gx + s - p[0]);
                if q.len() < 3 { continue; }
                self.fan(&clip(&q, |p| (p[0] - gx) - (p[1] - gz)), up, mat, col);
                self.fan(&clip(&q, |p| (p[1] - gz) - (p[0] - gx)), up, mat, col);
            }
        }
    }
    pub fn quad(&mut self, x: f32, z: f32, d: [f32; 2], len: f32, wid: f32, up: f32, mat: u32, col: u32) {
        let (l, w) = (len / 2.0, wid / 2.0);
        let q = [(-l, -w), (l, -w), (l, w), (-l, w)].map(|(a, b)| [x + d[0] * a - d[1] * b, z + d[1] * a + d[0] * b]);
        self.drape([q[0], q[1], q[2]], up, mat, col); self.drape([q[0], q[2], q[3]], up, mat, col);
    }
    /// An upright strip along a line, from height a to height b above the land.
    pub fn strip(&mut self, line: &[[f32; 2]], a: f32, b: f32, mat: u32, col: u32) {
        for q in line.windows(2) {
            let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]); let l = dx.hypot(dz); if l < 0.01 { continue; }
            let n = (l / 6.0).ceil() as usize; let nn = nm([-dz / l, 0.1, dx / l], mat);
            for k in 0..n { let o = self.v.len() as u32; for t in [k, k + 1] { let t = t as f32 / n as f32; let (x, z) = (q[0][0] + dx * t, q[0][1] + dz * t); let h = self.land.height(x, z); for y in [a, b] { self.v.push(V { pos: [x - self.ox, h + y, z - self.oz], nm: nn, col, uv: 0 }); } } self.i.extend([o, o + 1, o + 2, o + 2, o + 1, o + 3]); }
        }
    }
}
/// What is left of a shape when the quads are cut out of it.
pub fn pierce(t: Vec<[f32; 2]>, holes: &[[[f32; 2]; 4]]) -> Vec<Vec<[f32; 2]>> {
    let mut rest = vec![t]; for q in holes { let turn = area(q).signum(); let mut out = Vec::new(); for p in rest { if apart(&p, q) { out.push(p); continue; } let mut p = p; for k in 0..4 { let (a, b) = (q[k], q[(k + 1) % 4]); let side = |c: [f32; 2]| ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * turn; let o = clip(&p, |c| -side(c)); if o.len() > 2 && area(&o).abs() > 1e-3 { out.push(o); } p = clip(&p, side); if p.len() < 3 { break; } } } rest = out; if rest.is_empty() { break; } } rest
}
pub fn apart(p: &[[f32; 2]], q: &[[f32; 2]]) -> bool { [0, 1].iter().any(|&k| { let f = |l: &[[f32; 2]]| l.iter().fold((f32::MAX, f32::MIN), |m, c| (m.0.min(c[k]), m.1.max(c[k]))); let (a, b) = (f(p), f(q)); a.0 >= b.1 || b.0 >= a.1 }) }
fn clip(q: &[[f32; 2]], f: impl Fn([f32; 2]) -> f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(q.len() + 2);
    for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); let (u, v) = (f(a), f(b)); if u >= 0.0 { out.push(a); } if (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0) { let t = u / (u - v); out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]); } }
    out
}

/// What lies underfoot, two dots a metre: the triangles of a tile painted kind by kind, the road last.
pub fn fill(r: &mut [i8], t: [[f32; 2]; 3], q: i8) {
    let y0 = t.iter().map(|p| p[1]).fold(f32::MAX, f32::min).max(0.0); let y1 = t.iter().map(|p| p[1]).fold(f32::MIN, f32::max).min(512.0);
    for y in (y0 - 0.5).ceil().max(0.0) as i32..=((y1 - 0.5).floor() as i32).min(511) {
        let c = y as f32 + 0.5; let (mut a, mut b) = (f32::MAX, f32::MIN);
        for k in 0..3 { let (p, n) = (t[k], t[(k + 1) % 3]); if (p[1] <= c) != (n[1] <= c) { let x = p[0] + (n[0] - p[0]) * (c - p[1]) / (n[1] - p[1]); a = a.min(x); b = b.max(x); } }
        if a > b { continue; }
        let (x0, x1) = ((a - 0.5).ceil().max(0.0) as i32, ((b - 0.5).floor() as i32).min(511));
        if x0 <= x1 { r[(y * 512 + x0) as usize..=(y * 512 + x1) as usize].fill(q); }
    }
}

/// loosen() of src/pack.js: x, height over the land, z, compass yaw.
fn loosen(v: &Value, key: Key) -> Vec<[f32; 4]> {
    let (t, ys) = if let Some(a) = v.as_array() { (a[0].as_str(), Some(&a[1])) } else { (v.as_str(), None) };
    let u = |a: &[u8]| (a[0] as u32 | (a[1] as u32) << 8 | (a[2] as u32) << 16) as f32 / 100.0 - 2000.0;
    b64(t.unwrap_or("")).chunks_exact(8).enumerate().map(|(i, a)| { let y = match ys { Some(Value::Array(l)) => l.get(i).and_then(|q| q.as_f64()).unwrap_or(0.12) as f32, Some(q) => q.as_f64().unwrap_or(0.12) as f32, None => KERB }; [u(a) + key.0 as f32 * CELL, y, u(&a[3..]) + key.1 as f32 * CELL, (a[6] as u32 | (a[7] as u32) << 8) as f32 / 65536.0 * std::f32::consts::TAU] }).collect()
}

pub fn build(c: &Ctx, key: Key) -> Option<Built> {
    let name = format!("{}_{}", key.0, key.1);
    let p = Pack::read(&format!("{}/cells/{name}.json", c.dir)).ok()?;
    let street: Value = std::fs::read(format!("{}/cells/{name}.street.json", c.dir)).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or(Value::Null);
    let (ox, oz) = (key.0 as f32 * CELL, key.1 as f32 * CELL);
    let wells: Vec<&crate::metro::Well> = c.wells.iter().filter(|w| (w.x - ox - CELL / 2.0).abs() < CELL / 2.0 + 12.0 && (w.z - oz - CELL / 2.0).abs() < CELL / 2.0 + 12.0).collect(); let low = c.land.low.holes(ox - 40.0, oz - 40.0, ox + CELL + 40.0, oz + CELL + 40.0); let mut open = low.clone(); open.extend(wells.iter().filter(|w| w.open()).map(|w| w.hole()));
    let mut m = Maker { woods: &c.woods, holes: open, land: &c.land, ox, oz, v: Vec::new(), i: Vec::new(), weld: HashMap::new() };
    let mut out = Built { key, ground: Default::default(), walls: Default::default(), facts: Default::default(), trees: Default::default(), fine: 0, skin: c.woods.skin(key, &c.land), y: [f32::MAX, f32::MIN], puts: Vec::new(), solid: Vec::new(), posts: Vec::new(), rails: Vec::new(), pots: Vec::new(), ties: Vec::new(), rasters: Vec::new(), lamps: Vec::new(), roofs: Vec::new(), homes: Vec::new(), fronts: Vec::new(), stairs: Vec::new() };
    ground(&p, &mut m, &mut out);
    paint(c, &p, &mut m, key, &out.rasters);
    let none = Value::Null; let more = c.extra.get(&name).unwrap_or(&none); crate::extra::lawns(more, &mut m, &mut out);
    let shut = houses(c, &p, &name, more, &mut m, &mut out);
    for q in crate::extra::list(more, "church") { crate::extra::church(c, q, &mut m, &mut out, &shut); }
    crate::extra::walls(c, more, key, &mut m, &mut out);
    let iron = &c.tram["cells"][&name]; let mut masts = Vec::new(); crate::tram::lay(c, iron, key, &mut m, &out.rasters, &mut masts);
    c.trails.lay(c, key, &mut m, &mut out);
    things(c, &p, &street, more, key, &mut out);
    let mut line: crate::world::Grid<[f32; 4]> = crate::world::Grid::new(16.0); for (_, l) in crate::tram::rails(iron) { for q in l.windows(2) { let w = [q[0][0], q[0][1], q[1][0], q[1][1]]; line.add(key, w, w[0], w[1], w[2], w[3]); } } let halts: Vec<[f32; 5]> = crate::extra::list(iron, "halt").iter().map(|h| [0, 1, 2, 3, 4].map(|k| h[k].as_f64().unwrap_or(0.0) as f32)).collect();
    let railed = |x: f32, z: f32, r: f32| { let mut hit = false; line.near(x, z, r, |w| hit |= crate::world::seg_dist(x, z, [w[0], w[1]], [w[2], w[3]]).0 < r); hit || halts.iter().any(|h| { let (dx, dz) = (x - h[0], z - h[1]); (dx * h[2] + dz * h[3]).abs() < 16.8 && (1.2..4.4).contains(&((-dx * h[3] + dz * h[2]) * h[4])) }) };
    // nothing of the street stands in a house or in a yard with no way in, wherever the lists put it
    let halls: Vec<&([f32; 4], Vec<[f32; 2]>)> = c.halls.iter().filter(|h| h.0[2] > ox && h.0[0] < ox + CELL && h.0[3] > oz && h.0[1] < oz + CELL).collect();
    let within = |x: f32, z: f32| shut(x, z) || halls.iter().any(|h| x > h.0[0] && x < h.0[2] && z > h.0[1] && z < h.0[3] && inside(&h.1, x, z));
    let mut near: crate::world::Grid<[f32; 4]> = crate::world::Grid::new(16.0); for w in &out.solid { near.add(key, *w, w[0], w[1], w[2], w[3]); }
    let open = |x: f32, z: f32| -> bool { let Some(q) = c.net.nearest(x, z, 34.0, 9) else { return false }; let (dx, dz) = (q.at.x - x, q.at.z - z); let l = dx.hypot(dz); let n = (l / 0.4) as i32; !(1..n).any(|k| { let t = k as f32 / n as f32; let (px, pz) = (x + dx * t, z + dz * t); let mut hit = false; near.near(px, pz, 0.21, |w| hit |= crate::world::seg_dist(px, pz, [w[0], w[1]], [w[2], w[3]]).0 < 0.21 && (w[0] - w[2]).hypot(w[1] - w[3]) > 1.0); hit }) };
    let tables: Vec<u16> = c.names.list.iter().enumerate().filter(|n| n.1.starts_with("terrassa") || n.1.as_str() == "cadira").map(|n| n.0 as u16).collect();
    let grown: Vec<u16> = c.trees.iter().filter_map(|t| c.names.of(t)).collect(); out.puts.retain(|p| { let q = p.inst.pos; !(grown.contains(&p.model) && c.trails.blocks(key, q[0], q[2])) && !railed(q[0], q[2], 1.9) && !within(q[0], q[2]) && (!tables.contains(&p.model) || open(q[0], q[2])) }); out.posts.retain(|p| !within(p[0], p[1]) && !railed(p[0], p[1], 1.9)); out.lamps.retain(|p| !within(p[0], p[2]) && !railed(p[0], p[2], 1.9));
    tidy(c, key, &mut out);
    c.stairs.lay(c, key, &mut m, &mut out, within);
    below(c, key, &low, &mut out);
    // the entrances of the metro, and nothing else where they are
    if !wells.is_empty() { let takes = |x: f32, z: f32, r: f32| wells.iter().any(|w| w.takes(x, z, r)); out.puts.retain(|p| !takes(p.inst.pos[0], p.inst.pos[2], 0.3)); out.posts.retain(|p| !takes(p[0], p[1], 0.2)); out.lamps.retain(|p| !takes(p[0], p[2], 0.2)); }
    for w in wells.iter().filter(|w| (w.x / CELL).floor() as i32 == key.0 && (w.z / CELL).floor() as i32 == key.1) { let plain = rgba([1.0; 3], 0.5); for n in match w.kind { 0 => &["metro_entrada", "metro_well", "metro_stub"][..], 1 => &["metro_entrada", "metro_steps", "metro_stub"], 2 => &["metro_lift"], _ => &["metro_totem"] } { if let Some(model) = c.names.of(n) { out.puts.push(Put { model, inst: Inst { pos: [w.x, w.over(&c.land), w.z], yaw: w.yaw, sx: 1.0, sy: 1.0, tint: plain, phase: 10.0 + w.rise } }); } } out.solid.extend(w.walls()); }
    for v in &m.v { out.y[0] = out.y[0].min(v.pos[1]); out.y[1] = out.y[1].max(v.pos[1]); }
    for v in &out.skin.0 { out.y[1] = out.y[1].max(v.pos[1]); }
    for v in &out.walls.0 { out.y[1] = out.y[1].max(v.pos[1]); }
    crate::rays::facts(&m.v, &m.i, &mut out.facts[0]); crate::rays::wall_facts(&out.walls.0, &out.walls.1[..out.walls.1.len() - out.fine as usize], &mut out.facts[1]);
    if crate::rays::BOXES.load(std::sync::atomic::Ordering::Relaxed) { let w = &out.walls; let n = w.1.len() - out.fine as usize; out.trees = [crate::bvh::solid(|k| m.v[k as usize].pos, &m.i), crate::bvh::solid(|k| w.0[k as usize].pos, &w.1[..n])]; }
    out.ground = (m.v, m.i);
    Some(out)
}

/// How readily a thing makes room for another that stands on the same spot; 0 stays where it is.
fn gives(n: &str) -> u8 { if n.starts_with("contenidor") { 1 } else if ["works", "road_works", "tanca_obra", "skip", "scaffold"].iter().any(|k| n.starts_with(k)) { 2 } else if n == "van_white_bcn" || CARS.iter().any(|q| q.0 == n) { 3 } else if n.starts_with("aparcabicis") || n == "bicing_dock" { 4 } else if n.starts_with("moto_") { 5 } else if n.contains("bike") || n == "patinet" || n.starts_with("row") { 6 } else if ["trade_bin", "bin_side", "paperera", "cones", "kegs", "highbox", "notice", "pub_seat"].iter().any(|k| n.starts_with(k)) { 7 } else { 0 } }
/// The lists of the city know nothing of each other: where two things would stand in one another, the one that is easier to miss is left out, with what it would block.
fn tidy(c: &Ctx, key: Key, out: &mut Built) {
    struct Spot { q: [f32; 5], r: f32, k: usize, rank: u8 }
    let mut l: Vec<Spot> = out.puts.iter().enumerate().filter_map(|(k, p)| { let n = c.names.list.get(p.model as usize)?; let f = c.foot.get(p.model as usize)?; let i = &p.inst; let rank = gives(n); if f[4] < 0.3 && rank == 0 { return None; }
        let slim = rank == 0 && f[4] * i.sy > 2.3 && !["parada", "quiosc", "metro", "scaffold"].iter().any(|q| n.starts_with(q)); let (x0, x1, z0, z1) = if slim { (-0.14, 0.14, -0.14, 0.14) } else { (f[0] * i.sx, f[1] * i.sx, f[2] * i.sx, f[3] * i.sx) }; if (x1 - x0).max(z1 - z0) > 14.0 { return None; }
        let (mx, mz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0); let (s, o) = i.yaw.sin_cos(); let (long, wide) = (((z1 - z0) / 2.0 - 0.06).max(0.05), ((x1 - x0) / 2.0 - 0.06).max(0.05)); Some(Spot { q: [i.pos[0] + mx * o - mz * s, i.pos[2] + mx * s + mz * o, i.yaw, long, wide], r: long.hypot(wide), k, rank }) }).collect();
    l.sort_by_key(|s| (s.rank, s.k)); let mut near: crate::world::Grid<u32> = crate::world::Grid::new(8.0); let mut gone = HashSet::new(); let docks = (c.names.of("bicing_dock"), c.names.of("bicing_bike"));
    for (n, s) in l.iter().enumerate() { let mut hit = false; if s.rank > 0 { near.near(s.q[0], s.q[1], s.r, |m| { let o = &l[m as usize]; let pair = Some(out.puts[o.k].model) == docks.0 && Some(out.puts[s.k].model) == docks.1; if !hit && !pair && (o.q[0] - s.q[0]).hypot(o.q[1] - s.q[1]) < o.r + s.r && crate::life::apart(o.q, s.q).is_some() { hit = true; } }); }
        if hit { gone.insert(s.k); } else { let r = s.r; near.add(key, n as u32, s.q[0] - r, s.q[1] - r, s.q[0] + r, s.q[1] + r); } }
    if gone.is_empty() { return; } let at: Vec<([f32; 2], f32)> = l.iter().filter(|s| gone.contains(&s.k)).map(|s| ([out.puts[s.k].inst.pos[0], out.puts[s.k].inst.pos[2]], if s.rank == 3 { s.r + 0.2 } else { 0.0 })).collect(); let mut k = 0; out.puts.retain(|_| { k += 1; !gone.contains(&(k - 1)) });
    out.posts.retain(|p| !at.iter().any(|(q, _)| (p[0] - q[0]).abs() < 0.02 && (p[1] - q[1]).abs() < 0.02)); out.solid.retain(|w| !at.iter().any(|(q, r)| *r > 0.0 && (w[0] - q[0]).hypot(w[1] - q[1]) < *r && (w[2] - q[0]).hypot(w[3] - q[1]) < *r && (w[0] - w[2]).hypot(w[1] - w[3]) < 5.8));
}

fn ground(p: &Pack, m: &mut Maker, out: &mut Built) {
    let (v, ix): (Vec<u16>, Vec<u32>) = (p.get("v"), p.get("i"));
    let size = p.head["tile"].as_f64().unwrap_or(256.0) as f32;
    let white = rgba([1.0; 3], 1.0);
    let kerbs = p.lines("kerb");
    for t in p.head["tiles"].as_array().into_iter().flatten() {
        let t: Vec<i64> = t.as_array().into_iter().flatten().map(|x| x.as_i64().unwrap_or(0)).collect();
        let (tx, tz) = (t[0] as f32 * size, t[1] as f32 * size);
        let mut r = vec![-1i8; 512 * 512];
        for (o, kind, mat, up) in [(6, 1i8, PANOT, KERB), (10, 2, GRASS, KERB + 0.015), (14, 3, GRAVEL, KERB + 0.005), (22, 4, SAND, KERB + 0.005), (2, 0, ASPHALT, 0.0)] {
            let (vo, io, n) = (t[o] as usize, t[o + 2] as usize, t[o + 3] as usize);
            for q in ix[io..io + n].chunks_exact(3) {
                let a = [0, 1, 2].map(|k| { let i = (vo + q[k] as usize) * 2; [(v[i] as f32 - 2000.0) / 100.0, (v[i + 1] as f32 - 2000.0) / 100.0] });
                fill(&mut r, a.map(|c| [c[0] * 2.0, c[1] * 2.0]), kind);
                m.drape(a.map(|c| [c[0] + tx, c[1] + tz]), up, mat, white);
            }
        }
        for i in t[18] as usize..(t[18] + t[19]) as usize { m.strip(&kerbs.of(i), 0.0, KERB, STONE, rgba([0.42, 0.40, 0.37], 1.0)); }
        out.rasters.push(((t[0] as i32, t[1] as i32), r));
    }
    // water: the sea and the river lie at one height for all, a pond at that of its lowest bank
    let mut wet = vec![false; 64 * 64];
    for (k, sea) in [("river", true), ("pond", false)] {
        let (v, ix): (Vec<f32>, Vec<u32>) = (p.get(&format!("{k}.v")), p.get(&format!("{k}.i")));
        let n = v.len() / 2;
        let mut up: Vec<usize> = (0..n).collect();
        fn root(u: &mut [usize], mut i: usize) -> usize { while u[i] != i { u[i] = u[u[i]]; i = u[i]; } i }
        let mut same: HashMap<(i32, i32), usize> = HashMap::new();
        for i in 0..n { let k = ((v[i * 2] * 50.0).round() as i32, (v[i * 2 + 1] * 50.0).round() as i32); let j = *same.entry(k).or_insert(i); up[i] = j; }
        for q in ix.chunks_exact(3) { let a = root(&mut up, q[0] as usize); for &j in &q[1..] { let b = root(&mut up, j as usize); up[b] = a; } }
        let mut low = vec![f32::MAX; n];
        for i in 0..n { let r = root(&mut up, i); low[r] = low[r].min(m.land.height(v[i * 2], v[i * 2 + 1])); }
        let o = m.v.len() as u32;
        for i in 0..n { let r = root(&mut up, i); m.v.push(V { pos: [v[i * 2] - m.ox, if sea { WATER } else { low[r] - 0.45 }, v[i * 2 + 1] - m.oz], nm: nm([0.0, 1.0, 0.0], POOL), col: rgba([0.02, 0.06, 0.07], 1.0), uv: 0 }); }
        let sunk = if sea { m.land.low.sunk(WATER + 0.3) } else { Vec::new() };
        for q in ix.chunks_exact(3) { let c = [0, 1, 2].map(|k| [v[q[k] as usize * 2], v[q[k] as usize * 2 + 1]]); let near: Vec<_> = sunk.iter().filter(|h| !apart(&c, *h)).copied().collect(); if near.is_empty() { m.i.extend(q.iter().map(|i| i + o)); } else { for p in pierce(c.to_vec(), &near) { let b = m.v.len() as u32; let like = m.v[(q[0] + o) as usize]; for a in &p { m.v.push(V { pos: [a[0] - m.ox, WATER, a[1] - m.oz], ..like }); } for k in 1..p.len() as u32 - 1 { m.i.extend([b, b + k, b + k + 1]); } } }
            let t = [0, 1, 2].map(|k| [(v[q[k] as usize * 2] - m.ox) / 8.0, (v[q[k] as usize * 2 + 1] - m.oz) / 8.0]);
            let f = |k: usize, up: bool| { let a = t.iter().map(|c| c[k]); if up { a.fold(f32::MIN, f32::max) } else { a.fold(f32::MAX, f32::min) } };
            for j in f(1, false).floor().max(0.0) as usize..=(f(1, true).floor().clamp(0.0, 63.0) as usize) { for i in f(0, false).floor().max(0.0) as usize..=(f(0, true).floor().clamp(0.0, 63.0) as usize) { if inside(&t, i as f32 + 0.5, j as f32 + 0.5) { wet[j * 64 + i] = true; } } } }
    }
    let quay = rgba([0.36, 0.33, 0.29], 1.0);
    for k in ["bank", "parapet", "pondedge"] { let l = p.lines(k); let sandy: Vec<u8> = p.get("bankkind"); for i in 0..l.len() { let q = l.of(i); for w in q.windows(2) { out.solid.push([w[0][0], w[0][1], w[1][0], w[1][1]]); } if k == "bank" && sandy.get(i) == Some(&1) { continue; } if k == "parapet" { m.strip(&q, -1.5, 1.05, STONE, quay); } else { m.strip(&q, -3.0, KERB, STONE, quay); } } }
    // squares by the quays: earth only where there is a pavement, or its corners would stick out over the water
    let mut shore = vec![false; 64 * 64]; let l = p.lines("bank"); for i in 0..l.len() { for w in l.of(i).windows(2) { let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 2.0).ceil().max(1.0) as i32; for k in 0..=n { let u = k as f32 / n as f32; let (a, b) = ((w[0][0] + (w[1][0] - w[0][0]) * u - m.ox) / 8.0, (w[0][1] + (w[1][1] - w[0][1]) * u - m.oz) / 8.0); for (e, f) in [(-0.7f32, -0.7f32), (0.0, -0.7), (0.7, -0.7), (-0.7, 0.0), (0.0, 0.0), (0.7, 0.0), (-0.7, 0.7), (0.0, 0.7), (0.7, 0.7)] { let (i, j) = ((a + e).floor(), (b + f).floor()); if (0.0..64.0).contains(&i) && (0.0..64.0).contains(&j) { shore[j as usize * 64 + i as usize] = true; } } } } }
    // earth under everything, a hand lower, so that no slit shows the sky
    let col = rgba([0.12, 0.105, 0.075], 1.0);
    for j in 0..64 { for i in 0..64 { if wet[j * 64 + i] { continue; } let (x, z) = (m.ox + i as f32 * 8.0, m.oz + j as f32 * 8.0);
        if [(0.0, 0.0), (8.0, 0.0), (0.0, 8.0), (8.0, 8.0)].iter().all(|(a, b)| m.land.height(x + a, z + b).abs() < 0.02) && surface(&out.rasters, x + 4.0, z + 4.0) < 0 { continue; } // the sea
        if shore[j * 64 + i] { for r in 0..8 { let z = z + r as f32; let mut from = None; for k in 0..=8 { let dry = k < 8 && [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)].iter().all(|(a, b)| surface(&out.rasters, x + k as f32 + a, z + b) >= 0); if dry && from.is_none() { from = Some(k); } if !dry { if let Some(a) = from.take() { let (a, b) = (x + a as f32, x + k as f32); m.fan(&[[a, z], [b, z], [b, z + 1.0], [a, z + 1.0]], -0.3, SOIL, col); } } } } continue; }
        let q = [[x, z], [x + 8.0, z], [x + 8.0, z + 8.0], [x, z + 8.0]]; for p in pierce(q.to_vec(), &m.holes.iter().filter(|h| !apart(&q, *h)).copied().collect::<Vec<_>>()) { m.fan(&p, -0.3, SOIL, col); } } }
}
pub fn surface(r: &[(Key, Vec<i8>)], x: f32, z: f32) -> i8 { let (tx, tz) = ((x / 256.0).floor(), (z / 256.0).floor()); r.iter().find(|q| q.0 == (tx as i32, tz as i32)).map_or(-1, |q| q.1[(((z - tz * 256.0) * 2.0) as usize).min(511) * 512 + (((x - tx * 256.0) * 2.0) as usize).min(511)]) }

/// The least a ground storey needs for a door, in metres.
const DOOR: f32 = 2.9;
/// How high the floor of a house lies, from the lowest and highest ground along its walls to the street, all its free walls, and all of them. The highest door stands on the street; on a steep one a storey at most goes under it.
fn seat(street: (f32, f32), open: (f32, f32), any: (f32, f32)) -> f32 {
    if street.0 <= street.1 { let r = street.1 - street.0; return street.1 - ((r - 3.0).max(0.0) * 0.5).min(3.1); }
    let (lo, hi) = if open.0 <= open.1 { open } else { any }; if lo > hi { return 0.0; } lo + (hi - lo).min(0.6 + (hi - lo) * 0.5)
}

/// Lane lines, zebras with their stop lines.
fn paint(c: &Ctx, p: &Pack, m: &mut Maker, key: Key, r: &[(Key, Vec<i8>)]) {
    let (white, up) = (rgba([0.56, 0.55, 0.52], 1.0), 0.014);
    let own = p.head["cross"].as_u64().unwrap_or(0) as usize; let (x, side): (Vec<f32>, Vec<f32>) = (p.get("cross"), p.get("side")); let mut cross = Vec::new();
    for (i, q) in x.chunks_exact(5).enumerate() {
        let (cx, cz, a, w) = (q[0], q[1], q[2], q[3]); let (co, si) = (a.cos(), a.sin()); cross.push([cx, cz]); if i >= own { continue; }
        let t = |k: usize| { let v = side.get(i * 18 + k * 9 + 6).copied().unwrap_or(f32::NAN); if v.is_nan() { w / 2.0 } else { v } };
        let (tl, tr) = (t(0), t(1)); let (wide, mid) = (tl + tr, (tr - tl) / 2.0); let (px, pz) = (cx - si * mid, cz + co * mid); let n = ((wide + 0.3).round() as i32).max(2);
        let deep = if wide > 7.0 { 4.0 } else { 3.0 };
        for k in 0..n { let d = k as f32 - (n - 1) as f32 / 2.0; if d.abs() + 0.25 > wide / 2.0 { continue; } m.quad(px - si * d, pz + co * d, [co, si], deep, 0.5, up, PAINT, white); }
        if let Some(q) = c.net.nearest(cx, cz, 6.0, 6) { let e = q.e as usize; for way in if c.net.one[e] { &[1.0f32][..] } else { &[1.0, -1.0] } { let s = q.s - way * (deep / 2.0 + 1.0); if s < 1.0 || s > c.net.len[e] - 1.0 { continue; } let o = c.net.at(q.e, s); let h = c.net.w[e] / 2.0 - 0.3; let (from, to) = if c.net.one[e] { (-h, h) } else { (0.15, h) }; let l = (from + to) / 2.0; let (dx, dz) = (o.dx * way, o.dz * way); m.quad(o.x - dz * l, o.z + dx * l, [-dz, dx], to - from, 0.4, up, PAINT, white); } }
    }
    let free = |x: f32, z: f32| cross.iter().all(|q| (q[0] - x).hypot(q[1] - z) > 5.5);
    let mut done = HashSet::new();
    c.net.grid.near(m.ox + 256.0, m.oz + 256.0, 270.0, |i| { done.insert(c.net.segs[i as usize].e); });
    for e in done {
        let (n, k) = (&c.net, e as usize); let (w, l) = (n.w[k], n.len[k]); if n.rank[k] > 5 || l < 14.0 || w < 5.4 { continue; }
        let (from, to) = (-w / 2.0 + if n.parked[k] & 1 > 0 { 2.05 } else { 0.0 }, w / 2.0 - if n.parked[k] & 2 > 0 { 2.05 } else { 0.0 });
        let lanes = if n.one[k] { (((to - from) / 2.9) as i32).clamp(1, 5) } else { ((((to - from) / 2.0) / 2.9) as i32).max(1) };
        let mut rows: Vec<(f32, bool)> = Vec::new();
        if n.one[k] { for j in 1..lanes { rows.push((from + (to - from) * j as f32 / lanes as f32, false)); } } else { let mid = (from + to) / 2.0; rows.push((mid, lanes > 1)); for j in 1..lanes { for y in [-1.0, 1.0] { rows.push((mid + y * (to - from) / 2.0 * j as f32 / lanes as f32, false)); } } }
        for (off, solid) in rows { let mut s = 7.0; let (on, gap) = if solid || l - s < 18.0 { (3.0, 0.0) } else { (2.0, 3.5) };
            while s + on < l - 7.0 { let near = l - s < 25.0; let o = n.at(e, s + on / 2.0); let (x, z) = (o.x - o.dz * off, o.z + o.dx * off); if cell_of(x) == key.0 && cell_of(z) == key.1 && free(x, z) && surface(r, x, z) == 0 { m.quad(x, z, [o.dx, o.dz], on, 0.11, up, PAINT, white); } s += on + if near { 0.0 } else { gap }; } }
    }
}

struct House { rings: Vec<Vec<[f32; 2]>>, h: f32, y0: f32, lo: [f32; 2], hi: [f32; 2] }

fn houses(c: &Ctx, p: &Pack, name: &str, more: &Value, m: &mut Maker, out: &mut Built) -> impl Fn(f32, f32) -> bool {
    let ring = p.lines("ring"); let rings: Vec<u32> = p.get("rings"); let (mut h, mut mh, mut rh): (Vec<f32>, Vec<f32>, Vec<f32>) = (p.get("h"), p.get("mh"), p.get("rh"));
    let (mut mat, mut roof, mut usage): (Vec<u8>, Vec<u8>, Vec<u8>) = (p.get("mat"), p.get("roof"), p.get("use")); let mut col: Vec<i32> = p.get("col"); let mut rcol: Vec<i32> = p.get("rcol"); let (mut seed, mut year): (Vec<u16>, Vec<u16>) = (p.get("seed"), p.get("year"));
    let own = p.head["own"].as_u64().unwrap_or(u64::MAX) as usize; let gone: HashSet<u32> = c.hidden.get(name).into_iter().flatten().copied().chain(crate::extra::list(more, "hide").iter().filter_map(|v| v.as_u64()).map(|v| v as u32)).collect(); let hidden = Some(&gone); let known = h.len();
    let mut all: Vec<House> = (0..h.len()).map(|i| { let rings: Vec<Vec<[f32; 2]>> = (rings[i]..rings[i + 1]).map(|k| { let mut r = ring.of(k as usize); if r.len() > 1 && r[0] == r[r.len() - 1] { r.pop(); } r }).filter(|r| r.len() > 2).collect(); let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for q in rings.iter().take(1).flatten() { for k in 0..2 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); } } House { rings, h: h[i], y0: mh[i], lo, hi } }).collect();
    for q in crate::extra::list(more, "house") { let r = crate::extra::ring(q, 3); if r.len() < 3 { continue; } let f = |k: usize| q[k].as_f64().unwrap_or(0.0); let sd = (r[0][0].abs() * 10.0) as u32 as u16; let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for q in &r { for k in 0..2 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); } } h.push(f(0) as f32); mh.push(0.0); rh.push(0.0); mat.push(f(1) as u8); roof.push(0); usage.push(f(2) as u8); col.push(-1); rcol.push(if f(1) == 5.0 { 0x9b9a95 } else { -1 }); seed.push(sd); year.push(1985); all.push(House { rings: vec![r], h: f(0) as f32, y0: 0.0, lo, hi }); }
    let mut at: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    for (i, q) in all.iter().enumerate() { if q.rings.is_empty() || hidden.is_some_and(|s| s.contains(&(i as u32))) { continue; } for a in (q.lo[0] / 16.0).floor() as i32..=(q.hi[0] / 16.0).floor() as i32 { for b in (q.lo[1] / 16.0).floor() as i32..=(q.hi[1] / 16.0).floor() as i32 { at.entry((a, b)).or_default().push(i as u32); } } }
    let own_at = |x: f32, z: f32, me: usize| -> Option<usize> { at.get(&((x / 16.0).floor() as i32, (z / 16.0).floor() as i32)).into_iter().flatten().map(|&i| i as usize).find(|&i| { let q = &all[i]; i != me && q.y0 <= 1.0 && x >= q.lo[0] && x <= q.hi[0] && z >= q.lo[1] && z <= q.hi[1] && inside(&q.rings[0], x, z) && !q.rings[1..].iter().any(|r| inside(r, x, z)) }) };
    let mut bases: Vec<f32> = all.iter().enumerate().map(|(i, q)| if q.rings.is_empty() || q.y0 > 1.0 { 0.0 } else { let r = &q.rings[0]; let way = area(r).signum(); let (mut street, mut open, mut any) = ((f32::MAX, f32::MIN), (f32::MAX, f32::MIN), (f32::MAX, f32::MIN)); for k in 0..r.len() { let (a, b) = (r[k], r[(k + 1) % r.len()]); let l = (b[0] - a[0]).hypot(b[1] - a[1]); if l < 0.02 { continue; } let nr = [(b[1] - a[1]) / l * way, -(b[0] - a[0]) / l * way]; let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; let hs = [c.land.height(a[0], a[1]), c.land.height(b[0], b[1])]; let put = |m: &mut (f32, f32), up: f32| for h in hs { m.0 = m.0.min(h + up); m.1 = m.1.max(h + up); }; put(&mut any, 0.0); if own_at(mid[0] + nr[0] * 0.35, mid[1] + nr[1] * 0.35, i).is_some() { continue; } put(&mut open, KERB); let on = surface(&out.rasters, mid[0] + nr[0] * 1.3, mid[1] + nr[1] * 1.3); if on == 0 || on == 1 { put(&mut street, if on == 1 { KERB } else { 0.0 }); } } seat(street, open, any) }).collect();
    // a part that begins higher up stands on the house under it
    for i in 0..all.len() { let q = &all[i]; if q.rings.is_empty() || q.y0 <= 1.0 { continue; } let r = &q.rings[0]; let n = r.len() as f32; let m = r.iter().fold([0.0f32; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]); let j = own_at(m[0], m[1], i).or_else(|| r.iter().find_map(|p| own_at(p[0] + (m[0] - p[0]) * 0.1, p[1] + (m[1] - p[1]) * 0.1, i))); bases[i] = j.map_or_else(|| c.land.height(m[0], m[1]) + KERB, |j| bases[j]); }
    // how high the roof behind a wall lies, if there is a house
    let behind = |x: f32, z: f32, me: usize| -> f32 { let mut top = f32::MIN; for &i in at.get(&((x / 16.0).floor() as i32, (z / 16.0).floor() as i32)).into_iter().flatten() { let q = &all[i as usize]; if i as usize == me || q.y0 > 1.0 || bases[i as usize] + q.h <= top || x < q.lo[0] || x > q.hi[0] || z < q.lo[1] || z > q.hi[1] { continue; } if inside(&q.rings[0], x, z) && !q.rings[1..].iter().any(|r| inside(r, x, z)) { top = bases[i as usize] + q.h; } } top };
    let mut fine: Vec<u32> = Vec::new();
    for i in (0..known.min(own)).chain(known..h.len()) {
        let q = &all[i]; if q.rings.is_empty() || q.h < 1.5 { continue; }
        // the map draws some parapets of the metro as little houses
        if area(&q.rings[0]).abs() < 90.0 && c.wells.iter().any(|w| w.open() && w.x > q.lo[0] - 9.0 && w.x < q.hi[0] + 9.0 && w.z > q.lo[1] - 9.0 && w.z < q.hi[1] + 9.0) { continue; }
        if q.y0 < 2.0 { out.homes.push(q.rings.iter().map(|r| r.iter().map(|p| [p[0], p[1]]).collect()).collect()); for r in &q.rings { for k in 0..r.len() { let (a, b) = (r[k], r[(k + 1) % r.len()]); out.solid.push([a[0], a[1], b[0], b[1]]); } } }
        if hidden.is_some_and(|s| s.contains(&(i as u32))) { continue; }
        let r0 = &q.rings[0]; let ar = area(r0); if ar.abs() < 6.0 { continue; }
        let sd = seed[i] as i32; let mt = (mat[i] as usize).min(8);
        let base = bases[i];
        let rgb = { let mut k = if col[i] >= 0 { hex(col[i] as u32) } else { hex(PAL[mt][(hash(sd, 3) * PAL[mt].len() as f32) as usize]) }; let v = 0.9 + 0.2 * hash(sd, 9); for q in &mut k { *q *= v; } k };
        let pitched = roof[i] > 0 && roof[i] != 8 && rh[i] > 0.4 && q.rings.len() == 1; let eave = if pitched { q.h - rh[i].min(q.h * 0.45) } else { q.h };
        let parapet = if pitched || q.y0 > 2.0 { 0.0 } else { 0.75 + 0.35 * hash(sd, 12) };
        let storeys = |gf: f32| (((eave - gf - 0.3) / 3.1).round() as i32).clamp(0, 60) as u32;
        for (ri, r) in q.rings.iter().enumerate() {
            let way = if area(r) > 0.0 { 1.0 } else { -1.0 } * if ri == 0 { 1.0 } else { -1.0 };
            // fronts: runs of the outline that keep nearly one direction
            let n = r.len(); let dir = |k: usize| { let (a, b) = (r[k % n], r[(k + 1) % n]); let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-4); ([(b[0] - a[0]) / l, (b[1] - a[1]) / l], l) };
            let bends = |k: usize| { let (a, b) = (dir((k + n - 1) % n).0, dir(k).0); a[0] * b[0] + a[1] * b[1] < 0.978 }; let first = (0..n).find(|&k| bends(k)).unwrap_or(0); let mut k = 0;
            while k < n {
                let mut e = k + 1; while e < n && !bends(first + e) { e += 1; }
                let wide: f32 = (k..e).map(|j| dir(first + j).1).sum(); let mut u = 0.0; let ground = |p: [f32; 2]| c.land.height(p[0], p[1]) + KERB - base;
                for j in k..e {
                    let (a, b) = (r[(first + j) % n], r[(first + j + 1) % n]); let (d, l) = dir(first + j); let nr = [d[1] * way, -d[0] * way]; let (mx, mz) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
                    let next = behind(mx + nr[0] * 0.35, mz + nr[1] * 0.35, i); let free = next == f32::MIN; let next = if free { 0.0 } else { next - base }; let u0 = u; u += l; if next >= q.h - 0.2 || l < 0.02 { continue; }
                    let on = surface(&out.rasters, mx + nr[0] * 1.3, mz + nr[1] * 1.3); let front = ri == 0 && free && (on == 0 || on == 1) && mt != 7;
                    let gf = if eave > 7.0 { 4.0 } else { 0.0 }; let st = storeys(gf); let bays = ((wide / if front { 2.9 } else { 3.4 }).round() as u32).clamp(if wide > 1.15 { 1 } else { 0 }, 255);
                    let flags = mt as u32 | if front { STREET } else { 0 } | if usage[i] == 1 && front && eave > 5.0 && hash(sd, 31) < 0.82 { SHOP } else { 0 } | if !free || wide < 1.15 || (ri == 0 && !front && hash(sd + j as i32, 5) < 0.2) { BLIND } else { 0 };
                    let par = seed[i] as u32 | st << 16 | bays << 24; let nn = nm([nr[0], 0.0, nr[1]], 0);
                    let foot = |x: f32, z: f32| if q.y0 > 1.0 { base + q.y0 } else if !free { (base + next - 0.5).max(c.land.height(x, z) - 0.3) } else { c.land.height(x, z) - 0.3 };
                    // the map may draw one house over another: what would hang from the hidden front is left out
                    let clear = |t: f32, y: f32| [0.12, 0.5].iter().all(|o| behind(a[0] + d[0] * t + nr[0] * o, a[1] + d[1] * t + nr[1] * o, i) < y);
                    // each bay of the front stands on its own piece of the street: how high that lies over the floor of the house
                    let bw = wide / bays.max(1) as f32; let mut lvl = vec![f32::MIN; bays as usize]; if free && q.y0 <= 1.0 { let mut at = 0.0; for e in k..e { let (p, w) = (r[(first + e) % n], dir(first + e)); for b in (at / bw) as usize..=(((at + w.1) / bw) as usize).min(lvl.len().max(1) - 1) { if b >= lvl.len() { continue; } for t in [b as f32 * bw, (b + 1) as f32 * bw] { let t = (t - at).clamp(0.0, w.1); lvl[b] = lvl[b].max(ground([p[0] + w.0[0] * t, p[1] + w.0[1] * t])); } } at += w.1; } }
                    let even = lvl.iter().all(|l| l.abs() < 0.12 || *l == f32::MIN); let blind = flags & BLIND > 0 || bays == 0;
                    // the floor of a bay and how far its ground storey is pressed, or nothing where the street lies too high for a door
                    let floor = |b: u32| -> Option<(f32, f32)> { let l = lvl[b as usize]; if even || l == f32::MIN { Some((0.0, 1.0)) } else { (gf - l >= DOOR).then(|| (l, ((gf - l) / 4.0).min(1.0))) } };
                    // a piece of the wall, from y0 (or the ground) to y1 over the floor; at: a height, what the picture of the front has there, and how fast it goes on
                    let mut piece = |t: (f32, f32), y0: Option<f32>, y1: f32, at: (f32, f32, f32), flags: u32| { let o = out.walls.0.len() as u32; let col = rgba(rgb, flags as f32 / 255.0 + 0.001); for t in [t.0, t.1] { let p = [a[0] + d[0] * t, a[1] + d[1] * t]; for y in [y0.unwrap_or_else(|| (foot(p[0], p[1]) - base).min(y1)), y1] { out.walls.0.push(W { pos: [p[0] - m.ox, base + y, p[1] - m.oz], nm: nn, uv: [u0 + t, at.1 + (y - at.0) * at.2], size: [wide, eave], col, par }); } } out.walls.1.extend([o, o + 1, o + 2, o + 2, o + 1, o + 3]); };
                    let whole = (0.0, 0.0, 1.0); let up = eave + parapet;
                    if even || blind { piece((0.0, l), None, up, whole, flags); } else { let fh = ((eave - gf - if gf > 0.0 { 0.3 } else { 0.0 }).max(2.4)) / st.max(1) as f32; let plain = flags & !(STREET | SHOP);
                        for b in (u0 / bw) as u32..bays { let t = ((b as f32 * bw - u0).max(0.0), if b + 1 == bays { l } else { ((b + 1) as f32 * bw - u0).min(l) }); if t.0 >= l { break; } if t.1 - t.0 < 0.004 { continue; } let h = lvl[b as usize];
                            let from = if gf > 0.0 && gf - h >= DOOR { let s = ((gf - h) / 4.0).min(1.0); let g = h + 4.0 * s; piece(t, None, g, (h, 0.0, 1.0 / s), flags); let rest = gf - g; if rest > 0.01 { let k = (rest / fh).round().min(st as f32); if k >= 1.0 { piece(t, Some(g), gf, (g, gf, k * fh / rest), flags); } else { piece(t, Some(g), gf, (gf, gf - 0.01, 0.5), plain); } } gf }
                                else if gf == 0.0 && -h > fh * 0.75 && st > 0 { let k = (-h / fh).round().clamp(1.0, st as f32); piece(t, None, 0.0, (h, 0.0, k * fh / -h), flags); 0.0 }
                                else { let k = ((h + 0.35 - gf) / fh).ceil().clamp(0.0, st as f32); let y = if h < 0.45 && gf == 0.0 { f32::MIN } else { gf + k * fh }; if y > f32::MIN { piece(t, None, y, (y, -0.01, 1.0), plain); } y };
                            if from == f32::MIN { piece(t, None, up, whole, flags); } else { piece(t, Some(from), up, whole, flags); } } }
                    if flags & SHOP > 0 && gf > 0.0 { for b in 0..bays { let mid = (b as f32 + 0.5) * bw; if mid < u0 || mid > u { continue; } let Some((lie, s)) = floor(b) else { continue }; if !clear(mid - u0, base + lie + 3.55 * s) { continue; } let t = mid - u0; out.fronts.push(([a[0] + d[0] * t, base + lie + 3.55 * s, a[1] + d[1] * t], nr, bw)); } }
                    // a cornice under the roof and a ledge over the ground floor give the front its shadow
                    if front && mt != 4 && mt != 5 && l > 1.2 && eave > 5.0 && year[i] < 1975 { let stone = rgba([rgb[0] * 0.86 + 0.06, rgb[1] * 0.86 + 0.06, rgb[2] * 0.86 + 0.06], (BLIND | 6) as f32 / 255.0 + 0.001); let deep = 0.28 + 0.3 * hash(sd, 23); let mut ledges = vec![(eave - 0.32, eave - 0.06, deep), (eave - 0.52, eave - 0.32, deep * 0.55)]; if gf > 0.0 { ledges.push((gf - 0.02, gf + 0.14, 0.13)); } if st > 2 && hash(sd, 24) < 0.6 { let y = gf + (eave - gf) / st as f32 * (st - 1) as f32; ledges.push((y - 0.09, y + 0.07, 0.16)); }
                        for (y0, y1, w) in ledges { if !clear(l * 0.5, base + y0) { continue; } let p = |t: f32, o: f32| [a[0] + d[0] * t + nr[0] * o - m.ox, a[1] + d[1] * t + nr[1] * o - m.oz]; let (y0, y1) = (base + y0, base + y1); let (i0, i1, o0, o1) = (p(0.0, 0.0), p(l, 0.0), p(-0.02, w), p(l + 0.02, w)); for (c, nn) in [([(o0, y0), (o1, y0), (o1, y1), (o0, y1)], [nr[0], 0.0, nr[1]]), ([(i0, y1), (i1, y1), (o1, y1), (o0, y1)], [0.0, 1.0, 0.0]), ([(i0, y0), (i1, y0), (o1, y0), (o0, y0)], [0.0, -1.0, 0.0]), ([(i0, y0), (o0, y0), (o0, y1), (i0, y1)], [-d[0], 0.0, -d[1]]), ([(i1, y0), (o1, y0), (o1, y1), (i1, y1)], [d[0], 0.0, d[1]])] { let o = out.walls.0.len() as u32; for (q, y) in c { out.walls.0.push(W { pos: [q[0], y, q[1]], nm: nm(nn, 0), uv: [0.0, y - base], size: [1.0, y], col: stone, par: 0 }); } fine.extend([o, o + 1, o + 2, o, o + 2, o + 3]); } } }
                    // cloth over the shops, a glazed gallery up the middle, a pipe for the rain
                    if front && mt != 4 && mt != 5 && l > 1.2 && eave > 5.0 {
                        let s = |t: f32, o: f32| [a[0] + d[0] * t + nr[0] * o - m.ox, a[1] + d[1] * t + nr[1] * o - m.oz]; let mut put = |c: [([f32; 2], f32, [f32; 2]); 4], nn: [f32; 3], size: [f32; 2], col: u32, par: u32| { let o = out.walls.0.len() as u32; for (q, y, uv) in c { out.walls.0.push(W { pos: [q[0], y, q[1]], nm: nm(nn, 0), uv, size, col, par }); } fine.extend([o, o + 1, o + 2, o, o + 2, o + 3]); }; let up = [nr[0], 0.0, nr[1]]; let (left, right) = ([-d[0], 0.0, -d[1]], [d[0], 0.0, d[1]]); let plain = |c: [f32; 3]| rgba(c, (BLIND | 8) as f32 / 255.0 + 0.001);
                        if flags & SHOP > 0 && gf > 0.0 { let bw = wide / bays as f32; for b in 0..bays { let mid = (b as f32 + 0.5) * bw; if mid < u0 || mid > u || hash(sd + b as i32 * 13, 41) > 0.45 { continue; } let Some((lie, press)) = floor(b) else { continue }; if !clear(mid - u0, base + lie + 3.0 * press) { continue; } let c = [[0.30, 0.03, 0.03], [0.03, 0.10, 0.06], [0.03, 0.06, 0.16], [0.45, 0.32, 0.10], [0.42, 0.39, 0.33]][(hash(sd + b as i32, 42) * 4.99) as usize]; let (t, h, deep) = (mid - u0, bw * 0.5 - 0.2, 0.9 + 0.5 * hash(sd, 43)); let (y1, y0) = (base + lie + 3.28 * press, base + lie + 3.28 * press - 0.56); let n = [nr[0] * 0.5, 0.86, nr[1] * 0.5]; let z = [0.0; 2]; put([(s(t - h, deep), y0, z), (s(t + h, deep), y0, z), (s(t + h, 0.02), y1, z), (s(t - h, 0.02), y1, z)], n, [1.0; 2], plain(c), 0); put([(s(t - h, deep), y0 - 0.2, z), (s(t + h, deep), y0 - 0.2, z), (s(t + h, deep), y0, z), (s(t - h, deep), y0, z)], up, [1.0; 2], plain(c.map(|v| v * 0.8 + 0.03)), 0); } }
                        if st > 3 && bays > 2 && year[i] < 1945 && hash(sd, 44) < 0.34 { let bw = wide / bays as f32; let mid = ((bays / 2) as f32 + 0.5) * bw; if mid > u0 + 1.5 && mid < u - 1.5 && clear(mid - u0, base + gf + 1.0) && (even || lvl[(bays / 2) as usize] < gf - 2.0) { let fh = (eave - gf) / st as f32; let (t, h, deep) = (mid - u0, bw * 0.46, 0.95); let n = 1 + (hash(sd, 45) * (st - 2) as f32) as u32; let (y0, y1) = (base + gf + 0.05, base + gf + fh * n as f32 - 0.1); let tall = y1 - y0; let c = rgba([rgb[0] * 0.75 + 0.12, rgb[1] * 0.75 + 0.12, rgb[2] * 0.75 + 0.11], 4.0 / 255.0 + 0.001); let par = seed[i] as u32 | (n * 2) << 16 | 3 << 24; let trim = rgba([rgb[0] * 0.8 + 0.08, rgb[1] * 0.8 + 0.08, rgb[2] * 0.8 + 0.08], (BLIND | 6) as f32 / 255.0 + 0.001);
                            let mut side = |p: [f32; 2], q: [f32; 2], w: f32, nn: [f32; 3], par: u32| put([(p, y0, [0.0, 0.0]), (q, y0, [w, 0.0]), (q, y1, [w, tall]), (p, y1, [0.0, tall])], nn, [w, tall], c, par); side(s(t - h, deep), s(t + h, deep), h * 2.0, up, par); side(s(t - h, 0.0), s(t - h, deep), deep, left, par & 0xffffff | 1 << 24); side(s(t + h, deep), s(t + h, 0.0), deep, right, par & 0xffffff | 1 << 24);
                            for (ya, yb) in [(y0 - 0.22, y0), (y1, y1 + 0.16)] { let (h, e) = (h + 0.07, deep + 0.07); let z = [0.0, ya - base]; put([(s(t - h, e), ya, z), (s(t + h, e), ya, z), (s(t + h, e), yb, z), (s(t - h, e), yb, z)], up, [1.0, yb], trim, 0); for (y, ny) in [(ya, -1.0), (yb, 1.0)] { put([(s(t - h, 0.0), y, z), (s(t + h, 0.0), y, z), (s(t + h, e), y, z), (s(t - h, e), y, z)], [0.0, ny, 0.0], [1.0, y], trim, 0); } for (x, nn) in [(t - h, left), (t + h, right)] { put([(s(x, 0.0), ya, z), (s(x, e), ya, z), (s(x, e), yb, z), (s(x, 0.0), yb, z)], nn, [1.0, yb], trim, 0); } } } }
                        if k == j && wide > 4.0 && hash(sd, 46) < 0.6 { let (t, h, o) = (0.22, 0.055, 0.13); let (y0, y1) = (c.land.height(a[0], a[1]), base + eave - 0.5); let c = plain([0.16, 0.15, 0.14]); let z = [0.0; 2]; put([(s(t - h, o), y0, z), (s(t + h, o), y0, z), (s(t + h, o), y1, z), (s(t - h, o), y1, z)], up, [1.0; 2], c, 0); for (x, nn) in [(t - h, left), (t + h, right)] { put([(s(x, 0.0), y0, z), (s(x, o), y0, z), (s(x, o), y1, z), (s(x, 0.0), y1, z)], nn, [1.0; 2], c, 0); } }
                    }
                    // real balconies on the street side: a slab of stone and a railing of iron
                    if front && bays > 0 && st > 0 && mt != 4 && mt != 5 && year[i] < 1990 && wide > 2.6 {
                        let bw = wide / bays as f32; let fh = (eave - gf) / st.max(1) as f32; let deep = 0.45 + 0.35 * hash(sd, 17); let whole = hash(sd, 18) < 0.22;
                        for f in 0..st { if (f == 0 && gf == 0.0) || (hash(sd, 19) < 0.18) || (f + 1 == st && hash(sd, 20) < 0.4) { continue; } let y = base + gf + f as f32 * fh;
                            for b in 0..bays { let mid = (b as f32 + 0.5) * bw; if mid < u0 || mid > u || hash(sd + b as i32 * 7, 21) < 0.08 || !clear(mid - u0, y + 0.5) || (!even && lvl[b as usize] > y - base - 2.0) { continue; } let half = if whole { bw * 0.5 } else { (bw * 0.36).min(0.95) }; let t = mid - u0; let s = |v: f32, o: f32| [a[0] + d[0] * (t + v) + nr[0] * o - m.ox, a[1] + d[1] * (t + v) + nr[1] * o - m.oz];
                                let q = [s(-half, 0.0), s(half, 0.0), s(half, deep), s(-half, deep)]; let slab = rgba([rgb[0] * 0.8 + 0.05, rgb[1] * 0.8 + 0.05, rgb[2] * 0.8 + 0.05], (BLIND | 6) as f32 / 255.0 + 0.001); let iron = rgba([0.02, 0.022, 0.02], (RAIL | 6) as f32 / 255.0 + 0.001);
                                let mut face = |c: [([f32; 2], f32, f32); 4], nn: [f32; 3], col: u32| { let o = out.walls.0.len() as u32; for (q, y, uu) in c { out.walls.0.push(W { pos: [q[0], y, q[1]], nm: nm(nn, 0), uv: [uu, y - base], size: [1.0, y], col, par: 0 }); } fine.extend([o, o + 1, o + 2, o, o + 2, o + 3]); };
                                let (y0, y1) = (y - 0.12, y + 0.02); face([(q[0], y1, 0.0), (q[1], y1, 0.0), (q[2], y1, 0.0), (q[3], y1, 0.0)], [0.0, 1.0, 0.0], slab); face([(q[0], y0, 0.0), (q[1], y0, 0.0), (q[2], y0, 0.0), (q[3], y0, 0.0)], [0.0, -1.0, 0.0], slab); let up = [nr[0], 0.0, nr[1]]; face([(q[3], y0, 0.0), (q[2], y0, 0.0), (q[2], y1, 0.0), (q[3], y1, 0.0)], up, slab);
                                let r1 = y1 + 0.98; for (g, w, n2, l) in [(q[3], q[2], up, half * 2.0), (q[0], q[3], [-d[0], 0.0, -d[1]], deep), (q[1], q[2], [d[0], 0.0, d[1]], deep)] { let o = out.walls.0.len() as u32; for (q, y, uu, vv) in [(g, y1, 0.0, 0.0), (w, y1, l, 0.0), (w, r1, l, 0.98), (g, r1, 0.0, 0.98)] { out.walls.0.push(W { pos: [q[0], y, q[1]], nm: nm(n2, 0), uv: [uu, vv], size: [l, 0.98], col: iron, par: 0 }); } fine.extend([o, o + 1, o + 2, o, o + 2, o + 3]); }
                                if hash(sd + b as i32 * 3 + f as i32 * 41, 49) < 0.7 { let q = s(0.0, deep); out.ties.push([q[0] + m.ox, r1, q[1] + m.oz, nr[0].atan2(-nr[1]), half]); }
                                // what people keep out there: washing, flower pots, and here and there a flag
                                let old = m.ox > -500.0 && m.ox < 2050.0 && m.oz > -300.0 && m.oz < 1250.0; let pick = hash(sd + b as i32 * 11 + f as i32 * 29, 47); let h = |k: i32| hash(sd + b as i32 * 5 + f as i32 * 17 + k, 48); let mut cloth = |v0: f32, v1: f32, o: f32, ya: f32, yb: f32, c: [f32; 3], blows: u32| { let n = out.walls.0.len() as u32; for (v, y, low) in [(v0, yb, 1.0), (v1, yb, 1.0), (v1, ya, 0.0), (v0, ya, 0.0)] { let q = s(v, o); out.walls.0.push(W { pos: [q[0], y, q[1]], nm: nm(up, 0), uv: [v, low], size: [1.0; 2], col: rgba(c, (BLIND | 8) as f32 / 255.0 + 0.001), par: blows }); } fine.extend([n, n + 1, n + 2, n, n + 2, n + 3]); };
                                let (wash, pots) = if old { (0.17, 0.36) } else { (0.045, 0.17) }; let blows = 1 + (pick * 9000.0) as u32;
                                if pick < wash { let mut v = -half + 0.05; let mut k = 0; while v < half - 0.2 { let (w, l) = (0.16 + 0.30 * h(k), 0.30 + 0.50 * h(k + 1)); let w = w.min(half - 0.04 - v); let c = hex([0xe9e7e0, 0xdfe6ee, 0x3f5f8f, 0xc7d3dc, 0x9c3a34, 0xe3d2a6, 0x2f3336, 0x7fa08f, 0xd99a8e][(h(k + 2) * 8.99) as usize]); cloth(v, v + w, deep + 0.05, r1 - 0.03, r1 - 0.03 - l, c, blows + k as u32); v += w + 0.04 + 0.07 * h(k + 3); k += 4; } }
                                else if pick < pots { let n = 2 + (h(1) * 2.9) as i32; for k in 0..n { let v = -half + 0.16 + (half * 2.0 - 0.32) * (k as f32 + 0.5 * h(k + 9)) / n as f32; let q = s(v, deep + 0.09); out.pots.push([q[0] + m.ox, r1 - 0.30, q[1] + m.oz, nr[0].atan2(-nr[1])]); } }
                                else if pick < pots + 0.022 && half > 0.6 { let w = half.min(0.8); for k in 0..9 { let v = -w + 2.0 * w * k as f32 / 9.0; cloth(v, v + 2.0 * w / 9.0, deep + 0.04, r1 - 0.04, r1 - 0.04 - w * 1.33 / 1.0_f32.max(w * 1.6), if k % 2 == 0 { [0.80, 0.55, 0.02] } else { [0.62, 0.01, 0.02] }, blows); } }
                                else if deep > 0.56 && !whole { let q = s(0.18 * (h(3) - 0.5), deep * 0.42); out.rails.push([q[0] + m.ox, y1, q[1] + m.oz, nr[0].atan2(-nr[1])]); } } }
                    }
                }
                k = e;
            }
        }
        // the roof
        let tile = hash(sd, 14); let rc = if rcol[i] >= 0 { hex(rcol[i] as u32) } else if pitched || tile < 0.62 { [0.30 + 0.08 * hash(sd, 15), 0.135, 0.075] } else { [0.36, 0.35, 0.33] }; let rc = rgba(rc, if pitched { 1.0 } else { 0.0 }); let y = base + eave; out.roofs.push((if pitched { base + (eave + q.h) / 2.0 } else { y }, r0.clone()));
        if pitched {
            let cx = r0.iter().map(|q| q[0]).sum::<f32>() / r0.len() as f32; let cz = r0.iter().map(|q| q[1]).sum::<f32>() / r0.len() as f32;
            for k in 0..r0.len() { let (a, b) = (r0[k], r0[(k + 1) % r0.len()]); let g = glam::Vec3::new(b[0] - a[0], 0.0, b[1] - a[1]).cross(glam::Vec3::new(cx - a[0], q.h - eave, cz - a[1])).normalize_or_zero(); let g = if g.y < 0.0 { -g } else { g }; let o = m.v.len() as u32; for (q, y) in [(a, y), (b, y), ([cx, cz], base + q.h)] { m.v.push(V { pos: [q[0] - m.ox, y, q[1] - m.oz], nm: nm(g.to_array(), ROOF), col: rc, uv: 0 }); } m.i.extend([o, o + 1, o + 2]); }
        } else {
            let mut flat: Vec<f64> = Vec::new(); let mut holes = Vec::new(); for (k, r) in q.rings.iter().enumerate() { if k > 0 { holes.push(flat.len() / 2); } for q in r { flat.extend([q[0] as f64, q[1] as f64]); } }
            if let Ok(t) = earcutr::earcut(&flat, &holes, 2) { let o = m.v.len() as u32; for q in flat.chunks_exact(2) { m.v.push(V { pos: [q[0] as f32 - m.ox, y, q[1] as f32 - m.oz], nm: nm([0.0, 1.0, 0.0], ROOF), col: rc, uv: 0 }); } m.i.extend(t.iter().map(|&i| i as u32 + o)); }
            // the stair house that comes up through a flat roof
            let (cx, cz) = ((q.lo[0] + q.hi[0]) / 2.0, (q.lo[1] + q.hi[1]) / 2.0); if ar.abs() > 90.0 && eave > 8.0 && inside(r0, cx, cz) && !q.rings[1..].iter().any(|r| inside(r, cx, cz)) { let (d, _) = { let (a, b) = (r0[0], r0[1]); let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01); ([(b[0] - a[0]) / l, (b[1] - a[1]) / l], l) }; block(m, cx, cz, d, 1.7, 1.3, y, y + 2.5, rgba([rgb[0] * 0.9, rgb[1] * 0.9, rgb[2] * 0.9], 1.0)); }
        }
    }
    out.fine = fine.len() as u32; out.walls.1.extend(fine);
    move |x: f32, z: f32| at.get(&((x / 16.0).floor() as i32, (z / 16.0).floor() as i32)).into_iter().flatten().any(|&i| { let q = &all[i as usize]; q.y0 < 2.0 && x >= q.lo[0] && x <= q.hi[0] && z >= q.lo[1] && z <= q.hi[1] && inside(&q.rings[0], x, z) && !q.rings[1..].iter().any(|r| inside(r, x, z)) })
}
pub fn block(m: &mut Maker, x: f32, z: f32, d: [f32; 2], w: f32, l: f32, y0: f32, y1: f32, col: u32) {
    let q = [(-w, -l), (w, -l), (w, l), (-w, l)].map(|(a, b)| [x + d[0] * a - d[1] * b - m.ox, z + d[1] * a + d[0] * b - m.oz]);
    let mut f = |c: [([f32; 2], f32); 4], n: [f32; 3]| { let o = m.v.len() as u32; for (q, y) in c { m.v.push(V { pos: [q[0], y, q[1]], nm: nm(n, 1), col, uv: 0 }); } m.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); };
    f([(q[0], y1), (q[1], y1), (q[2], y1), (q[3], y1)], [0.0, 1.0, 0.0]);
    for k in 0..4 { let (a, b) = (q[k], q[(k + 1) % 4]); let g = (b[0] - a[0]).hypot(b[1] - a[1]); f([(a, y0), (b, y0), (b, y1), (a, y1)], [(b[1] - a[1]) / g, 0.0, -(b[0] - a[0]) / g]); }
}

/// The roads below: their floor and walls, the roof and lamps of the tunnels, a face at every mouth and a parapet round what lies open. Nothing stands in the air over them.
fn below(c: &Ctx, key: Key, holes: &[[[f32; 2]; 4]], out: &mut Built) {
    use crate::below::HIGH; let (low, land) = (&c.land.low, &c.land); let (ox, oz) = (key.0 as f32 * CELL, key.1 as f32 * CELL); let gone = |x: f32, z: f32| holes.iter().any(|q| inside(q, x, z)); if !holes.is_empty() { out.puts.retain(|p| !gone(p.inst.pos[0], p.inst.pos[2])); out.posts.retain(|p| !gone(p[0], p[1])); out.lamps.retain(|p| !gone(p[0], p[2])); }
    let l = &mut out.walls; let mut put = |q: [([f32; 2], f32, [f32; 2]); 4], n: [f32; 3], mat: u32, lit: bool, size: [f32; 2], par: u32| { let o = l.0.len() as u32; let col = rgba([0.68, 0.67, 0.64], (mat | if lit { STREET } else { 0 }) as f32 / 255.0 + 0.001); for (p, y, uv) in q { l.0.push(W { pos: [p[0] - ox, y, p[1] - oz], nm: nm(n, 0), uv, size, col, par }); } l.1.extend([o, o + 1, o + 2, o, o + 2, o + 3]); };
    for &(i, k) in low.here(key) { let ri = i; let r = &low.roads[i as usize]; let k = k as usize; let (a, b) = (k, k + 1); let (roof, lit) = (r.roof[k], r.lit[k]); let (l0, r0, l1, r1) = (r.rim(a, 1.0), r.rim(a, -1.0), r.rim(b, 1.0), r.rim(b, -1.0)); let (y0, y1) = (r.y[a], r.y[b]); let (s0, s1) = (r.s[a], r.s[b]); let h = r.w * 0.5; let (dx, dz) = ((r.pts[b][0] - r.pts[a][0]) / (s1 - s0).max(1e-3), (r.pts[b][1] - r.pts[a][1]) / (s1 - s0).max(1e-3));
        let lanes = ((r.w - 1.6) / 3.3).round().max(1.0) as u32; let lift = 0.004 * (i % 5) as f32; let past = |p: [f32; 2], way: f32, end: bool| if end { [p[0] + dx * way * 0.2, p[1] + dz * way * 0.2] } else { p }; let (first, last) = (k == 0, b + 1 == r.pts.len()); { let lap = 1.0 + 0.24 / r.w; let (l0, r0, l1, r1) = (r.rim(a, lap), r.rim(a, -lap), r.rim(b, lap), r.rim(b, -lap)); let h = h * lap; put([(past(l0, -1.0, first), y0 + lift, [s0, h]), (past(l1, 1.0, last), y1 + lift, [s1, h]), (past(r1, 1.0, last), y1 + lift, [s1, -h]), (past(r0, -1.0, first), y0 + lift, [s0, -h])], [0.0, 1.0, 0.0], 12, lit, [r.w, 9.0], lanes | (r.one as u32) << 8); }
        // a road that opens into another has no wall there
        let free = |p: [f32; 2], y: f32| { let mut f = true; low.each(p[0], p[1], 0.0, |o| if o.road != i && o.inner && o.margin > 0.3 && (o.y - y).abs() < 2.8 && o.deep > 0.25 { f = false; }); f }; let cut = |p: [f32; 2]| { let mut f = false; low.each(p[0], p[1], 0.0, |o| if o.road != i && !o.roof && o.margin > 0.3 { f = true; }); f };
        for (side, p, q) in [(1.0f32, l0, l1), (-1.0, r0, r1)] { let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]; let n = [-dz * -side, 0.0, dx * -side]; let out2 = [-n[0], -n[2]]; if !free([mid[0] + out2[0] * 0.15, mid[1] + out2[1] * 0.15], (y0 + y1) / 2.0) { continue; } let top = |p: [f32; 2], y: f32, deep: f32| if roof { y + HIGH } else { land.height(p[0], p[1]) + if deep > 0.7 { 0.85 } else { 0.0 } }; let (t0, t1) = (top(p, y0, r.deep[a]), top(q, y1, r.deep[b])); if t0 - y0 < 0.02 && t1 - y1 < 0.02 { continue; }
            put([(p, y0 - 0.1, [s0, 0.0]), (q, y1 - 0.1, [s1, 0.0]), (q, t1, [s1, t1 - y1]), (p, t0, [s0, t0 - y0])], n, 9, lit, [1.0, HIGH], 0);
            if !roof && r.deep[a].min(r.deep[b]) > 0.7 && !cut([mid[0] + out2[0] * 0.5, mid[1] + out2[1] * 0.5]) { let o = |p: [f32; 2]| [p[0] + out2[0] * 0.24, p[1] + out2[1] * 0.24]; let (po, qo) = (o(p), o(q)); put([(p, t0, [s0, 0.0]), (q, t1, [s1, 0.0]), (qo, t1, [s1, 0.24]), (po, t0, [s0, 0.24])], [0.0, 1.0, 0.0], 11, false, [1.0; 2], 0); put([(po, t0 - 1.1, [s0, 0.0]), (qo, t1 - 1.1, [s1, 0.0]), (qo, t1, [s1, 1.1]), (po, t0, [s0, 1.1])], [-n[0], 0.0, -n[2]], 11, false, [1.0; 2], 0); } }
        // where a wide road goes on into a narrow one, the rest of its end is closed
        for (at, way, end) in [(a, -1.0f32, k == 0), (b, 1.0, k + 2 == r.pts.len())] { if !end || r.deep[at] < 0.7 { continue; } let (p, q) = (r.rim(at, 1.0), r.rim(at, -1.0)); let y = r.y[at]; let n = (r.w / 0.4).ceil() as usize; let on = |t: f32| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]; let shut = |i: usize| { let c = on((i as f32 + 0.5) / n as f32); let mut f = true; low.each(c[0] + dx * way * 0.35, c[1] + dz * way * 0.35, 0.0, |o| if o.road != ri && o.inner && o.margin > 0.0 && (o.y - y).abs() < 2.8 { f = false; }); f }; let mut i = 0; while i < n { let mut e = i; while e < n && shut(e) { e += 1; } if e > i { let (c, d) = (on(i as f32 / n as f32), on(e as f32 / n as f32)); let top = |p: [f32; 2]| if roof { y + HIGH } else { land.height(p[0], p[1]) + 0.85 }; let l = r.w * (e - i) as f32 / n as f32; put([(c, y - 0.1, [0.0, 0.0]), (d, y - 0.1, [l, 0.0]), (d, top(d), [l, top(d) - y]), (c, top(c), [0.0, top(c) - y])], [-dx * way, 0.0, -dz * way], 9, lit, [1.0, HIGH], 0); } i = e + 1; } }
        if roof { put([(l0, y0 + HIGH, [s0, h]), (l1, y1 + HIGH, [s1, h]), (r1, y1 + HIGH, [s1, -h]), (r0, y0 + HIGH, [s0, -h])], [0.0, -1.0, 0.0], 10, lit, [r.w, 9.0], 0);
            for (at, way, open) in [(a, -1.0f32, k > 0 && !r.roof[k - 1] || k == 0 && r.deep[a] < HIGH + 1.4 && !r.tunnel), (b, 1.0, k + 1 < r.roof.len() && !r.roof[k + 1])] { let end = k == 0 && way < 0.0 || k + 2 == r.pts.len() && way > 0.0; let next_open = end && { let p = r.pts[at]; let mut f = false; low.each(p[0] + dx * way * 1.5, p[1] + dz * way * 1.5, 0.0, |o| if o.road != i && !o.roof && (o.y - r.y[at]).abs() < 1.5 { f = true; }); f }; if !(open && !end || next_open) { continue; }
                let (p, q) = (r.rim(at, 1.0), r.rim(at, -1.0)); let y = r.y[at] + HIGH; let (tp, tq) = (land.height(p[0], p[1]) + 0.85, land.height(q[0], q[1]) + 0.85); let n = [dx * way, 0.0, dz * way]; put([(p, y, [0.0, 0.0]), (q, y, [r.w, 0.0]), (q, tq.max(y), [r.w, tq - y]), (p, tp.max(y), [0.0, tp - y])], n, 11, false, [1.0; 2], 1); let o = |p: [f32; 2]| [p[0] - dx * way * 0.24, p[1] - dz * way * 0.24]; let (po, qo) = (o(p), o(q)); put([(p, tp, [0.0, 0.0]), (q, tq, [r.w, 0.0]), (qo, tq, [r.w, 0.24]), (po, tp, [0.0, 0.24])], [0.0, 1.0, 0.0], 11, false, [1.0; 2], 0); put([(po, tp - 1.0, [0.0, 0.0]), (qo, tq - 1.0, [r.w, 0.0]), (qo, tq, [r.w, 1.0]), (po, tp, [0.0, 1.0])], [-n[0], 0.0, -n[2]], 11, false, [1.0; 2], 0); } }
        for y in [y0, y1] { out.y[0] = out.y[0].min(y); } }
}
fn things(c: &Ctx, p: &Pack, street: &Value, more: &Value, key: Key, out: &mut Built) {
    let pts: Vec<f32> = p.get("pts"); let n = &c.net;
    let put = |out: &mut Built, name: &str, x: f32, up: f32, z: f32, yaw: f32, sx: f32, sy: f32, tint: u32| { if let Some(k) = c.names.of(name) { out.puts.push(Put { model: k, inst: Inst { pos: [x, c.land.height(x, z) + up, z], yaw, sx, sy, tint, phase: hash((x * 10.0) as i32, (z * 10.0) as i32) } }); } };
    let plain = rgba([1.0; 3], 0.5); let leafy = |x: f32, z: f32| { let h = hash((x * 5.0) as i32, (z * 5.0) as i32); rgba([0.56 + 0.12 * h, 0.60 + 0.06 * h, 0.58], 0.5) }; let own = |k: &str| ["hedge", "shrub", "flower_bed", "ivy_wall", "oleander", "pittosporum"].iter().any(|n| k.starts_with(n)); // the plants of place.js carry their own brightness
    // trees: the points of the map with what place.js decided for each
    let green = b64(street["green"]["trees"].as_str().unwrap_or(""));
    for (i, q) in pts.chunks_exact(6).filter(|q| q[0] == 0.0).enumerate() { let Some(g) = green.get(i * 5..i * 5 + 5) else { break }; let (x, z) = (q[1], q[2]); let (sx, sy) = (g[1] as f32 / 120.0, g[2] as f32 / 120.0); let t = g[4] as f32 / 255.0; let h = hash((x * 7.0) as i32, (z * 7.0) as i32);
        let Some(kind) = c.trees.get(g[0] as usize) else { continue }; let by = n.nearest(x, z, 15.0, 6); let street = by.as_ref().filter(|_| surface(&out.rasters, x, z) != 2).map(|q| n.name[q.e as usize] as i32); let (kind, [sx, sy]) = c.flora.tree(q[5], kind, [sx, sy], x, z, street); put(out, kind, x, KERB, z, h * 6.283, sx, sy, rgba([0.86 + 0.3 * t, 0.93 + 0.13 * t, 0.95 - 0.03 * t].map(|v| v * 0.5), 0.5)); out.posts.push([x, z, 0.16 * sx.max(0.6)]);
        if g[3] == 1 || g[3] == 2 { let a = n.nearest(x, z, 20.0, 7).map_or(0.0, |q| q.at.dx.atan2(-q.at.dz)); put(out, &format!("tree_pit/{}", g[3] - 1), x, KERB, z, a, 1.0, 1.0, plain); } if g[3] == 2 { if let Some(f) = c.flora.pit(x, z, street.unwrap_or(0)) { put(out, f, x + (h - 0.5) * 0.2, KERB - 0.02, z, h * 40.0, 0.85 + 0.3 * t, 0.8 + 0.4 * h, leafy(x, z)); } } }
    for a in b64(street["green"]["plants"].as_str().unwrap_or("")).chunks_exact(11) { let u = |k: usize| (a[k] as u32 | (a[k + 1] as u32) << 8 | (a[k + 2] as u32) << 16) as f32 / 100.0 - 2000.0; let Some(Some(k)) = c.plants.get(a[0] as usize) else { continue }; let s = a[9] as f32 / 100.0; let (x, z, yaw) = (u(1) + key.0 as f32 * CELL, u(4) + key.1 as f32 * CELL, a[8] as f32 / 256.0 * 6.283); for (k, d, s) in c.flora.plant(k, s, x, z) { put(out, k, x + yaw.cos() * d, KERB + a[7] as f32 / 60.0, z + yaw.sin() * d, yaw, s, s, if own(k) { plain } else { leafy(x, z) }); } }
    // yards and gardens the lists of the city know nothing of
    let had: Vec<[f32; 2]> = out.posts.iter().map(|p| [p[0], p[1]]).collect();
    for q in crate::extra::list(more, "tree") { let (x, z) = (q[0].as_f64().unwrap_or(0.0) as f32, q[1].as_f64().unwrap_or(0.0) as f32); if had.iter().any(|p| (p[0] - x).abs() < 3.5 && (p[1] - z).abs() < 3.5) || [(0.0, 0.0), (1.5, 0.0), (-1.5, 0.0), (0.0, 1.5), (0.0, -1.5)].iter().any(|o| !matches!(surface(&out.rasters, x + o.0, z + o.1), 1 | 2)) { continue; } let h = |k| hash((x * 7.0) as i32 + k * 31, (z * 7.0) as i32); let s = 0.55 + 0.4 * h(1); put(out, c.flora.yard(h(2)), x, KERB, z, h(3) * 6.283, s, s, rgba([0.44, 0.48, 0.46], 0.5)); out.posts.push([x, z, 0.16]); }
    let o = [key.0 as f32 * CELL, key.1 as f32 * CELL]; let mut more_green = Vec::new(); c.flora.scattered(o, [o[0] + CELL, o[1] + CELL], |k, x, z, h| more_green.push((k.to_string(), x, z, h)));
    for (k, x, z, h) in more_green { if [(0.0, 0.0), (1.1, 0.0), (-1.1, 0.0), (0.0, 1.1), (0.0, -1.1)].iter().any(|q| surface(&out.rasters, x + q.0, z + q.1) != 2) || out.posts.iter().any(|p| (p[0] - x).abs() < 1.3 && (p[1] - z).abs() < 1.3) { continue; } put(out, &k, x, KERB, z, h * 6.283, 0.75 + 0.5 * h, 0.75 + 0.5 * h, leafy(x, z)); }
    let l = &street["layout"]; let list = |v: &Value| if v.is_null() { Vec::new() } else { loosen(v, key) };
    for q in list(&l["street_lamp"]) { let name = if (q[0] > -380.0 && q[0] < 1400.0) && (q[2] > -250.0 && q[2] < 1250.0) { "fanal_antic" } else { "fanal_eixample" }; put(out, name, q[0], q[1], q[2], q[3], 1.0, 1.0, plain); out.lamps.push([q[0], c.land.height(q[0], q[2]) + if name == "fanal_antic" { 3.6 } else { 6.6 }, q[2]]); out.posts.push([q[0], q[2], 0.12]); }
    for (k, model, r) in [("litter_bin", "paperera", 0.24), ("bollard", "pilona", 0.1), ("bus_stop", "parada_bus", 0.0), ("road_works", "road_works", 1.5)] { for q in list(&l[k]) { put(out, model, q[0], q[1], q[2], q[3], 1.0, 1.0, plain); if r > 0.0 { out.posts.push([q[0], q[2], r]); } } }
    for q in list(&l["park_bench"]) { put(out, if hash((q[0] * 10.0) as i32, (q[2] * 10.0) as i32) < 0.16 { "cadira" } else { "banc_fusta" }, q[0], q[1], q[2], q[3], 1.0, 1.0, plain); }
    for q in list(&l["traffic_light"]) { put(out, "semafor", q[0], q[1], q[2], q[3], 1.0, 1.0, plain); out.posts.push([q[0], q[2], 0.1]); }
    if let Some(t) = l["things"].as_object() { for (k, v) in t { let name = if c.names.of(k).is_some() { k.clone() } else { format!("{k}/0") }; for q in list(v) { put(out, &name, q[0], q[1], q[2], q[3], 1.0, 1.0, plain); if !matches!(k.as_str(), "fallen_leaves" | "gutter_litter" | "steam_vent" | "swing") { out.posts.push([q[0], q[2], 0.3]); } } } }
    for d in l["docks"].as_array().into_iter().flatten() { let yaw = d[0].as_f64().unwrap_or(0.0) as f32; let s: Vec<f32> = d[2].as_array().into_iter().flatten().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect(); for (i, q) in s.chunks_exact(2).enumerate() { put(out, "bicing_dock", q[0], KERB, q[1], yaw, 1.0, 1.0, plain); if hash(q[0] as i32 * 3 + i as i32, 8) < 0.62 { let (f, g) = (yaw.sin(), -yaw.cos()); put(out, "bicing_bike", q[0] - f * 0.75, KERB, q[1] - g * 0.75, yaw, 1.0, 1.0, plain); } out.posts.push([q[0], q[1], 0.3]); } if let Some(q) = d[1].as_array() { put(out, "bicing_totem", q[0].as_f64().unwrap_or(0.0) as f32, KERB, q[1].as_f64().unwrap_or(0.0) as f32, yaw, 1.0, 1.0, plain); } }

    // rows of parked cars and motorbikes
    for r in l["rows"].as_array().into_iter().flatten() {
        let f = |k: usize| r[k].as_f64().unwrap_or(0.0) as f32; let (e, sd, a, b, kind) = (r[0].as_u64().unwrap_or(0) as u32, f(1).signum(), f(2), f(3), r[4].as_str().unwrap_or("p")); if e as usize >= n.n { continue; } let w = n.w[e as usize]; let dir = if n.one[e as usize] { 1.0 } else { sd };
        if kind == "h" { continue; }
        if kind == "m" { let mut s = a + 0.4; let mut j = 0; while s < b - 0.4 { if hash(j + e as i32 * 7, 3) < 0.84 { let o = n.at(e, s); let k = w / 2.0 - 1.12; let (x, z) = (o.x - o.dz * sd * k, o.z + o.dx * sd * k); put(out, "moto_parked", x, 0.0, z, (-o.dz * sd).atan2(-o.dx * sd) + (hash(j, e as i32) - 0.5) * 0.2, 1.0, 1.0, rgba(hex(BODY[(hash(j * 3, e as i32) * 20.0) as usize]), 1.0)); out.posts.push([x, z, 0.45]); } s += 0.95 + hash(j * 3, 70) * 0.25; j += 1; } continue; }
        let mut s = a + 0.35; let mut j = 0i32; while s < b - 3.6 { let h = |k: i32| hash(e as i32 * 37 + j, k); let mut pick = h(1) * 92.0; let mut q = CARS[0]; for t in CARS { pick -= t.1 as f32; if pick <= 0.0 { q = t; break; } } if s + q.2 > b { q = CARS[5]; if s + q.2 > b + 0.2 { break; } }
            if h(2) > 0.07 { let o = n.at(e, s + q.2 / 2.0); let k = w / 2.0 - 0.2 - q.3; let (x, z) = (o.x - o.dz * sd * k, o.z + o.dx * sd * k); let (dx, dz) = (o.dx * dir, o.dz * dir); let col = if q.0 == "taxi_bcn" || q.0 == "white_van" { 0xf1f1ee } else { BODY[(h(4) * 20.0) as usize] }; put(out, q.0, x, 0.0, z, dx.atan2(-dz) + (h(5) - 0.5) * 0.03, 1.0, 1.0, rgba(hex(col), 0.0));
                let (l2, w2) = (q.2 / 2.0, q.3); let c4 = [(-l2, -w2), (l2, -w2), (l2, w2), (-l2, w2)].map(|(a, b)| [x + dx * a - dz * b, z + dz * a + dx * b]); for i in 0..4 { let (a, b) = (c4[i], c4[(i + 1) % 4]); out.solid.push([a[0], a[1], b[0], b[1]]); } }
            s += q.2 + 0.5 + h(6) * h(6) * 1.3; j += 1; }
    }
}
