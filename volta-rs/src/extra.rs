// What the city's own files leave out, from data/extra.json (bake/extra.py): houses, churches, lawns, pitches, pools, walls and trees.
use crate::cell::{fill, inside, surface, Built, Ctx, Maker, BLIND, RAIL, W};
use crate::models::{nm, rgba, V};
use crate::world::{hash, Key, CELL, KERB};
use serde_json::Value;

pub fn ring(v: &Value, from: usize) -> Vec<[f32; 2]> { let l: Vec<f32> = v.as_array().into_iter().flatten().skip(from).map(|q| q.as_f64().unwrap_or(0.0) as f32 / 10.0).collect(); l.chunks_exact(2).map(|q| [q[0], q[1]]).collect() }
pub fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] { v[k].as_array().map_or(&[], |l| l) }
fn n(v: &Value, k: usize) -> f32 { v[k].as_f64().unwrap_or(0.0) as f32 }

pub const TILES: u32 = 8 | BLIND; pub const ASHLAR: u32 = 3 | BLIND; const PLASTER: u32 = 2 | BLIND; pub const FLAT: u32 = 8 | BLIND;
/// A building put together from its own frame: u along, v across, y up from its floor.
pub struct Mason<'a> { pub out: &'a mut Vec<W>, pub ix: &'a mut Vec<u32>, pub m: [f32; 2], pub d: [f32; 2], pub y: f32, pub o: [f32; 2] }
impl Mason<'_> {
    pub fn quad(&mut self, q: [[f32; 3]; 4], n: [f32; 3], c: [f32; 3], flags: u32) {
        let o = self.out.len() as u32; let d = self.d; let nn = nm([d[0] * n[0] - d[1] * n[1], n[2], d[1] * n[0] + d[0] * n[1]], 0); let tall = q.iter().map(|p| p[2]).fold(0.0, f32::max); let along = n[1].abs() > n[0].abs();
        for p in q { let (u, v) = (p[0], p[1]); self.out.push(W { pos: [self.m[0] + d[0] * u - d[1] * v - self.o[0], self.y + p[2], self.m[1] + d[1] * u + d[0] * v - self.o[1]], nm: nn, uv: [if along { u + 60.0 } else { v + 60.0 }, p[2]], size: [120.0, tall + 2.0], col: rgba(c, flags as f32 / 255.0 + 0.001), par: 0 }); }
        self.ix.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
    }
    pub fn block(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], f: u32) {
        let [x0, z0, y0] = a; let [x1, z1, y1] = b;
        self.quad([[x0, z0, y0], [x1, z0, y0], [x1, z0, y1], [x0, z0, y1]], [0.0, -1.0, 0.0], c, f); self.quad([[x0, z1, y0], [x1, z1, y0], [x1, z1, y1], [x0, z1, y1]], [0.0, 1.0, 0.0], c, f);
        self.quad([[x0, z0, y0], [x0, z1, y0], [x0, z1, y1], [x0, z0, y1]], [-1.0, 0.0, 0.0], c, f); self.quad([[x1, z0, y0], [x1, z1, y0], [x1, z1, y1], [x1, z0, y1]], [1.0, 0.0, 0.0], c, f); self.quad([[x0, z0, y1], [x1, z0, y1], [x1, z1, y1], [x0, z1, y1]], [0.0, 0.0, 1.0], c, f);
    }
    /// A round-headed or pointed shape on a wall. at: middle of its foot; side: 0 a wall across (u fixed), 1 a wall along (v fixed); way: which way it looks.
    pub fn arch(&mut self, at: [f32; 3], side: usize, way: f32, w: f32, h: f32, point: bool, c: [f32; 3], f: u32) {
        let n = if side == 0 { [way, 0.0, 0.0] } else { [0.0, way, 0.0] }; let p = |a: f32, y: f32| if side == 0 { [at[0], at[1] + a, at[2] + y] } else { [at[0] + a, at[1], at[2] + y] }; let s = h - w; self.quad([p(-w, 0.0), p(w, 0.0), p(w, s), p(-w, s)], n, c, f);
        let head = |t: f32| { let a = t * std::f32::consts::PI; let (x, y) = (-a.cos() * w, a.sin() * w); (x, s + if point { y.powf(0.8) * w.powf(0.2) * 1.25 } else { y }) }; for k in 0..6 { let (a, b) = (head(k as f32 / 6.0), head((k + 1) as f32 / 6.0)); self.quad([p(a.0, s), p(b.0, s), p(b.0, b.1), p(a.0, a.1)], n, c, f); }
    }
    pub fn disc(&mut self, u: f32, y: f32, way: f32, r: f32, c: [f32; 3]) { for k in 0..8 { let q = |j: usize| { let a = j as f32 / 16.0 * std::f32::consts::TAU; [u, a.cos() * r, y + a.sin() * r] }; let j = k * 2; self.quad([[u, 0.0, y], q(j), q(j + 1), q(j + 2)], [way, 0.0, 0.0], c, FLAT); } }
}


/// Settles which end of every church is its front, the one nearer to a street, and what data/churches.json corrects by hand; that stays with the church as its tenth entry.
pub fn settle(more: &mut std::collections::HashMap<String, Value>, net: &crate::world::Net) {
    let fix: Value = std::fs::read(format!("{}/data/churches.json", env!("CARGO_MANIFEST_DIR"))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
    for c in more.values_mut().filter_map(|v| v["church"].as_array_mut()).flatten() { let f = fix[format!("{:.0},{:.0}", n(c, 0), n(c, 1))].clone(); let (d, a) = ([n(c, 2), n(c, 3)], n(c, 4));
        let far = |s: f32| { let p = [n(c, 0) + d[0] * a * s, n(c, 1) + d[1] * a * s]; net.nearest(p[0], p[1], 60.0, 9).map_or(99.0, |q| (q.at.x - p[0]).hypot(q.at.z - p[1])) }; if (far(1.0) < far(-1.0)) != (f["turn"] == true) { c[2] = (-d[0]).into(); c[3] = (-d[1]).into(); }
        for (k, q) in [(6, "year"), (7, "height")] { if f[q].is_number() { c[k] = f[q].clone(); } } if let Some(l) = c.as_array_mut() { l.truncate(9); l.push(f); } }
}
/// A church: nave and aisles, a front with its rose, an apse, and a tower or, on the small and the late ones, a wall for the bells.
pub fn church(c: &Ctx, v: &Value, m: &mut Maker, out: &mut Built, shut: &impl Fn(f32, f32) -> bool) {
    let mid = [n(v, 0), n(v, 1)]; let mut d = [n(v, 2), n(v, 3)]; let (a, b) = (n(v, 4), n(v, 5)); let year = n(v, 6); let tag = n(v, 7); let sd = (mid[0] * 3.0) as i32; let h = |k: i32| hash(sd, k);
    if v[9]["plan"] == "vicenc" { return crate::vicenc::build(c, [mid, d, [a, b]], m, out); }
    // a front that looks at the wall of a house changes ends, unless it was settled by hand
    let room = |s: f32| (1..=8).take_while(|k| { let u = (a + *k as f32) * s; !shut(mid[0] + d[0] * u, mid[1] + d[1] * u) }).count(); if v[9]["turn"].is_null() && room(-1.0) < 4 && room(1.0) > room(-1.0) + 1 { d = [-d[0], -d[1]]; }
    let ground = |u: f32, w: f32| c.land.height(mid[0] + d[0] * u - d[1] * w, mid[1] + d[1] * u + d[0] * w); let bn = if b > 6.5 { b * 0.58 } else { b }; let door = (bn * 0.32).clamp(0.9, 1.7);
    // how high the door lies over the street, and the steps up to it
    let porch = { let at = |u: f32, w: f32| [mid[0] + d[0] * u - d[1] * w, mid[1] + d[1] * u + d[0] * w]; let barred = |u: f32, w: f32| { let p = at(u, w); shut(p[0], p[1]) || surface(&out.rasters, p[0], p[1]) == 0 || c.wells.iter().any(|q| q.takes(p[0], p[1], 0.2)) }; crate::porch::plan(&ground, &barred, a, b, bn, door, if year >= 1945.0 { 0.16 } else { 0.48 }, v[9]["rise"].as_f64().map(|q| q as f32)) };
    let y = porch.y; let low = [(-a, b), (-a, -b), (a, b), (a, -b)].iter().map(|q| ground(q.0, q.1)).fold(f32::MAX, f32::min) - y - 0.5; let own = |k: &str| -> Option<[f32; 3]> { let l = v[9][k].as_array()?; Some([0, 1, 2].map(|i| l.get(i).and_then(|q| q.as_f64()).unwrap_or(0.0) as f32)) };
    let late = year >= 1945.0; let aisles = b > 6.5; let bn = if aisles { b * 0.58 } else { b }; let top = if tag > 5.0 { (tag * 0.62).clamp(5.0, 22.0) } else { (bn * 1.75).clamp(5.0, 17.0) }; let ridge = top + bn * if late { 0.32 } else { 0.55 };
    let stone = if late { [[0.52, 0.47, 0.40], [0.40, 0.20, 0.13], [0.60, 0.57, 0.50]][(h(1) * 2.99) as usize] } else { [[0.47, 0.39, 0.28], [0.52, 0.44, 0.33], [0.42, 0.37, 0.30]][(h(1) * 2.99) as usize] }; let stone = own("stone").unwrap_or(stone); let wall = if late { if h(2) < 0.5 { 1 | BLIND } else { PLASTER } } else { ASHLAR }; let trim = stone.map(|q| q * 0.8 + 0.05); let tile = [0.31, 0.135, 0.075]; let glass = [0.030, 0.045, 0.075]; let dark = [0.02, 0.018, 0.016]; let wood = [0.10, 0.05, 0.025];
    let mut ix = Vec::new(); let mut k = Mason { out: &mut out.walls.0, ix: &mut ix, m: mid, d, y, o: [m.ox, m.oz] }; let end = a - bn * 0.8;
    // nave
    for s in [-1.0f32, 1.0] {
        k.quad([[-a, s * bn, low], [end, s * bn, low], [end, s * bn, top], [-a, s * bn, top]], [0.0, s, 0.0], stone, wall); k.quad([[-a - 0.3, s * (bn + 0.35), top - 0.15], [end, s * (bn + 0.35), top - 0.15], [end, 0.0, ridge], [-a - 0.3, 0.0, ridge]], [0.0, s * 0.5, 0.85], tile, TILES);
        let side = if aisles { b } else { bn }; let eave = if aisles { top * 0.55 } else { top };
        if aisles { k.quad([[-a, s * b, low], [end, s * b, low], [end, s * b, eave], [-a, s * b, eave]], [0.0, s, 0.0], stone, wall); k.quad([[-a, s * (b + 0.3), eave - 0.1], [end, s * (b + 0.3), eave - 0.1], [end, s * bn, eave + bn * 0.3], [-a, s * bn, eave + bn * 0.3]], [0.0, s * 0.4, 0.9], tile, TILES); for e in [-a, end] { let w = if e < 0.0 { -1.0 } else { 1.0 }; k.quad([[e, s * bn, low], [e, s * b, low], [e, s * b, eave], [e, s * bn, eave + bn * 0.3]], [w, 0.0, 0.0], stone, wall); } }
        let bays = ((end + a) / 5.2).round().max(1.0); let w = (end + a) / bays; for j in 0..bays as i32 { let u = -a + (j as f32 + 0.5) * w; let tall = eave * 0.5; k.arch([u, s * (side + 0.03), eave * 0.32], 1, s, 0.62, tall + 0.35, !late, trim, FLAT); k.arch([u, s * (side + 0.05), eave * 0.32 + 0.14], 1, s, 0.46, tall, !late, glass, FLAT); if aisles { k.arch([u, s * (bn + 0.04), top * 0.55 + bn * 0.34], 1, s, 0.5, (top * 0.36).max(1.2), !late, glass, FLAT); }
            if !late { let u = -a + j as f32 * w; if j > 0 { let q = [side, side + 0.75]; let (v0, v1) = if s > 0.0 { (q[0], q[1]) } else { (-q[1], -q[0]) }; k.block([u - 0.38, v0, low], [u + 0.38, v1, eave * 0.86], stone, wall); } } }
    }
    // the front, a hand before the nave and higher than its roof
    let f = -a - 0.25; k.quad([[f, -bn - 0.3, low], [f, bn + 0.3, low], [f, bn + 0.3, top + 0.5], [f, -bn - 0.3, top + 0.5]], [-1.0, 0.0, 0.0], stone, wall); k.quad([[f, -bn - 0.3, top + 0.5], [f, bn + 0.3, top + 0.5], [f, 0.25, ridge + 0.9], [f, -0.25, ridge + 0.9]], [-1.0, 0.0, 0.0], stone, wall); k.quad([[f + 0.5, -bn - 0.3, top + 0.5], [f + 0.5, bn + 0.3, top + 0.5], [f + 0.5, 0.25, ridge + 0.9], [f + 0.5, -0.25, ridge + 0.9]], [1.0, 0.0, 0.0], stone, wall);
    for s in [-1.0f32, 1.0] { k.quad([[f, s * (bn + 0.3), low], [f + 0.5, s * (bn + 0.3), low], [f + 0.5, s * (bn + 0.3), top + 0.5], [f, s * (bn + 0.3), top + 0.5]], [0.0, s, 0.0], stone, wall); k.quad([[f - 0.12, s * (bn + 0.42), top + 0.5], [f + 0.5, s * (bn + 0.42), top + 0.5], [f + 0.5, 0.0, ridge + 1.15], [f - 0.12, 0.0, ridge + 1.15]], [0.0, s * 0.5, 0.85], trim, FLAT); }
    let dh = (top * 0.42).clamp(3.0, 5.6); for (j, q) in [(0.55, trim), (0.28, stone.map(|v| v * 0.6)), (0.0, wood)].into_iter().enumerate() { k.arch([f - 0.03 - j as f32 * 0.02, 0.0, 0.0], 0, -1.0, door + q.0, dh + q.0, !late, q.1, FLAT); } k.quad([[f - 0.09, -0.03, 0.0], [f - 0.09, 0.03, 0.0], [f - 0.09, 0.03, dh - 0.3], [f - 0.09, -0.03, dh - 0.3]], [-1.0, 0.0, 0.0], dark, FLAT); 
    if bn > 3.4 { let r = (bn * 0.36).min(2.6); let y = (dh + 0.9 + r).max(top * 0.80); k.disc(f - 0.03, y, -1.0, r + 0.35, trim); k.disc(f - 0.05, y, -1.0, r, glass); for j in 0..6 { let g = j as f32 / 6.0 * std::f32::consts::PI; let (s, c) = g.sin_cos(); let (e, t) = (r, 0.05); k.quad([[f - 0.07, c * e + s * t, y + s * e - c * t], [f - 0.07, c * e - s * t, y + s * e + c * t], [f - 0.07, -c * e - s * t, y - s * e + c * t], [f - 0.07, -c * e + s * t, y - s * e - c * t]], [-1.0, 0.0, 0.0], trim, FLAT); } k.disc(f - 0.08, y, -1.0, r * 0.26, trim); }
    // apse
    let r = bn * 0.92; let hi = top * 0.86; for j in 0..5 { let g = |i: i32| { let t = (i as f32 / 5.0 - 0.5) * std::f32::consts::PI; [end + t.cos() * r * 0.86, t.sin() * r] }; let (p, q) = (g(j), g(j + 1)); let t = ((j as f32 + 0.5) / 5.0 - 0.5) * std::f32::consts::PI; k.quad([[p[0], p[1], low], [q[0], q[1], low], [q[0], q[1], hi], [p[0], p[1], hi]], [t.cos(), t.sin(), 0.0], stone, wall); k.quad([[p[0], p[1], hi], [q[0], q[1], hi], [end, 0.0, hi + r * 0.45], [end, 0.0, hi + r * 0.45]], [t.cos() * 0.4, t.sin() * 0.4, 0.8], tile, TILES); }
    k.quad([[end, -bn, low], [end, bn, low], [end, bn, top], [end, -bn, top]], [1.0, 0.0, 0.0], stone, wall); k.quad([[end, -bn, top], [end, bn, top], [end, 0.0, ridge], [end, 0.0, ridge]], [1.0, 0.0, 0.0], stone, wall);
    if b < 5.2 || (late && h(4) < 0.5) { // a wall for the bells
        let (w, t) = (1.5, 3.4); let y0 = ridge + 0.4; k.block([f, -w, y0 - 1.0], [f + 0.55, w, y0 + t], stone, wall); for s in [-0.7, 0.7] { k.arch([f - 0.03, s, y0 + 0.6], 0, -1.0, 0.42, 1.9, false, dark, FLAT); k.arch([f + 0.58, s, y0 + 0.6], 0, 1.0, 0.42, 1.9, false, dark, FLAT); } k.block([f - 0.1, -w - 0.15, y0 + t], [f + 0.65, w + 0.15, y0 + t + 0.25], trim, FLAT); k.block([f + 0.2, -0.05, y0 + t], [f + 0.3, 0.05, y0 + t + 1.4], dark, FLAT); k.block([f + 0.2, -0.38, y0 + t + 0.85], [f + 0.3, 0.38, y0 + t + 0.96], dark, FLAT);
    } else {
        let t = (b * 0.46).clamp(3.0, 5.6); let s = if v[9]["tower"] == "left" { -1.0 } else if v[9]["tower"] == "right" || h(5) < 0.5 { 1.0 } else { -1.0 }; let high = if tag > 5.0 { tag.max(top * 1.4) } else { top * 1.75 + 3.0 }; let (u0, u1) = (-a + 0.1, -a + 0.1 + t); let (v0, v1) = if s > 0.0 { (b - t + 0.6, b + 0.6) } else { (-b - 0.6, -b + t - 0.6) }; k.block([u0, v0, low], [u1, v1, high], stone, wall);
        for y in [high * 0.62, high - 5.4, high] { k.block([u0 - 0.2, v0 - 0.2, y - 0.16], [u1 + 0.2, v1 + 0.2, y + 0.16], trim, FLAT); } let (cu, cv) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0); for (at, side, way) in [([u0 - 0.03, cv], 0, -1.0), ([u1 + 0.03, cv], 0, 1.0), ([cu, v0 - 0.03], 1, -1.0), ([cu, v1 + 0.03], 1, 1.0)] { k.arch([at[0], at[1], high - 4.5], side, way, t * 0.22, 3.6, !late, dark, FLAT); k.arch([at[0], at[1], high * 0.36], side, way, 0.3, 1.8, false, dark, FLAT); }
        let peak = if late { 1.6 } else { t * 1.1 }; for (p, q, n) in [([u0, v0], [u1, v0], [0.0, -0.8, 0.5]), ([u1, v0], [u1, v1], [0.8, 0.0, 0.5]), ([u1, v1], [u0, v1], [0.0, 0.8, 0.5]), ([u0, v1], [u0, v0], [-0.8, 0.0, 0.5])] { k.quad([[p[0], p[1], high + 0.16], [q[0], q[1], high + 0.16], [cu, cv, high + peak], [cu, cv, high + peak]], n, tile, TILES); } k.block([cu - 0.05, cv - 0.05, high + peak - 0.2], [cu + 0.05, cv + 0.05, high + peak + 1.7], dark, FLAT); k.block([cu - 0.05, cv - 0.45, high + peak + 1.0], [cu + 0.05, cv + 0.45, high + peak + 1.12], dark, FLAT);
    }
    // the balconies stay at the end of the list
    let at = out.walls.1.len() - out.fine as usize; out.walls.1.splice(at..at, ix);
    let p = |u: f32, w: f32| [mid[0] + d[0] * u - d[1] * w, mid[1] + d[1] * u + d[0] * w]; porch.lay(&ground, &p, trim, m, out); let q = [p(-a - 0.3, -b), p(-a - 0.3, b), p(a, b), p(a, -b)]; for i in 0..4 { let (s, e) = (q[i], q[(i + 1) % 4]); out.solid.push([s[0], s[1], e[0], e[1]]); } out.roofs.push((y + top, q.to_vec()));
}

/// Lawns, pitches with their lines, pools, playgrounds: laid only where the game knows nothing but paving.
pub fn lawns(v: &Value, m: &mut Maker, out: &mut Built) {
    for q in list(v, "lawn") {
        let kind = n(q, 0) as i32; let r = ring(q, 1); if r.len() < 3 { continue; } let mut flat = Vec::new(); for p in &r { flat.extend([p[0] as f64, p[1] as f64]); } let Ok(t) = earcutr::earcut(&flat, &[], 2) else { continue };
        let (mut on, mut all) = (0, 0); for c in t.chunks_exact(3) { let a = [r[c[0]], r[c[1]], r[c[2]]]; for w in [[0.33, 0.33], [0.1, 0.45], [0.45, 0.1], [0.45, 0.45]] { let p = [0, 1].map(|k| a[0][k] + (a[1][k] - a[0][k]) * w[0] + (a[2][k] - a[0][k]) * w[1]); all += 1; on += (surface(&out.rasters, p[0], p[1]) == 1) as i32; } } if on * 10 < all * 7 { continue; }
        let sd = (r[0][0] * 7.0) as i32; let (mat, col, id) = match kind { 0 => (15, [1.0; 3], 2i8), 1 => (19, [[0.10, 0.22, 0.34], [0.12, 0.27, 0.15], [0.36, 0.12, 0.07], [0.24, 0.24, 0.23]][(hash(sd, 1) * 3.99) as usize], 1), 2 => (8, [0.02, 0.06, 0.07], -1), 3 => (19, [[0.40, 0.16, 0.08], [0.10, 0.25, 0.30], [0.42, 0.33, 0.18]][(hash(sd, 2) * 2.99) as usize], 1), _ => (19, [0.36, 0.13, 0.06], 1) };
        for c in t.chunks_exact(3) { let a = [r[c[0]], r[c[1]], r[c[2]]]; m.drape(a, KERB + if kind == 2 { 0.03 } else { 0.022 }, mat, rgba(col, 1.0)); for (k, g) in &mut out.rasters { let o = [k.0 as f32 * 256.0, k.1 as f32 * 256.0]; fill(g, a.map(|p| [(p[0] - o[0]) * 2.0, (p[1] - o[1]) * 2.0]), id); } }
        if kind == 2 { for i in 0..r.len() { let (a, b) = (r[i], r[(i + 1) % r.len()]); out.solid.push([a[0], a[1], b[0], b[1]]); } let mut l = r.clone(); l.push(r[0]); m.strip(&l, 0.0, KERB + 0.09, 18, rgba([0.6, 0.58, 0.52], 1.0)); }
        if (kind == 1 || kind == 4) && r.len() < 9 { // its lines, along the longer side
            let (a, b, l) = (0..r.len()).map(|i| { let (a, b) = (r[i], r[(i + 1) % r.len()]); (a, b, (b[0] - a[0]).hypot(b[1] - a[1])) }).max_by(|a, b| a.2.total_cmp(&b.2)).unwrap(); let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let f = |p: &[f32; 2]| [p[0] * d[0] + p[1] * d[1], p[1] * d[0] - p[0] * d[1]]; let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for p in &r { let q = f(p); for k in 0..2 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); } }
            let (cu, cv, hl, hw) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (hi[0] - lo[0]) / 2.0 - 1.0, (hi[1] - lo[1]) / 2.0 - 0.8); if hl > 5.0 && hw > 3.0 { let at = |u: f32, w: f32| [d[0] * (cu + u) - d[1] * (cv + w), d[1] * (cu + u) + d[0] * (cv + w)]; let white = rgba([0.62, 0.62, 0.60], 1.0); let up = KERB + 0.035; let mut line = |u: f32, w: f32, l: f32, t: f32| { let p = at(u, w); m.quad(p[0], p[1], d, l, t, up, 19, white); }; for s in [-1.0, 1.0] { line(0.0, s * hw, hl * 2.0, 0.07); line(s * hl, 0.0, 0.07, hw * 2.0); line(s * (hl - 4.6), 0.0, 0.07, 4.6); for e in [-1.0, 1.0] { line(s * (hl - 2.3), e * 2.3, 4.6, 0.07); } } line(0.0, 0.0, 0.07, hw * 2.0);
                if kind == 1 { for s in [-1.0f32, 1.0] { let p = at(s * (hl + 0.3), 0.0); let g = m.land.height(p[0], p[1]) + KERB; let iron = rgba([0.12, 0.13, 0.14], 1.0); crate::cell::block(m, p[0], p[1], d, 0.07, 0.07, g, g + 3.0, iron); let q = at(s * (hl - 0.6), 0.0); let r = at(s * (hl - 0.15), 0.0); crate::cell::block(m, r[0], r[1], d, 0.45, 0.05, g + 2.9, g + 3.0, iron); crate::cell::block(m, q[0], q[1], d, 0.03, 0.9, g + 2.75, g + 3.8, rgba([0.75, 0.75, 0.73], 1.0)); let b = at(s * (hl - 0.86), 0.0); crate::cell::block(m, b[0], b[1], d, 0.22, 0.22, g + 3.03, g + 3.06, rgba([0.6, 0.12, 0.03], 1.0)); out.posts.push([p[0], p[1], 0.1]); } }
                else { let p = at(0.0, 0.0); let g = m.land.height(p[0], p[1]) + KERB; crate::cell::block(m, p[0], p[1], d, 0.02, hw, g, g + 0.95, rgba([0.10, 0.11, 0.10], 1.0)); } }
        }
    }
}

fn len(a: [f32; 2], b: [f32; 2]) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// Garden walls, fences, hedges, and the low wall with railings round a school, which leaves its gate open.
pub fn walls(c: &Ctx, v: &Value, key: Key, m: &mut Maker, out: &mut Built) {
    let mut fine: Vec<u32> = Vec::new(); let o = [key.0 as f32 * CELL, key.1 as f32 * CELL];
    for q in list(v, "wall") {
        let kind = n(q, 0) as i32; let r = ring(q, 1); let sd = (r[0][0] * 5.0) as i32; let gate = if kind == 3 { (0..r.len() - 1).flat_map(|i| [0.25, 0.5, 0.75].map(|t| [0, 1].map(|k| r[i][k] + (r[i + 1][k] - r[i][k]) * t))).filter_map(|p| c.net.nearest(p[0], p[1], 40.0, 9).map(|q| (p, (q.at.x - p[0]).hypot(q.at.z - p[1])))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) } else { None };
        for w in r.windows(2) { let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]); let k = (l / 3.0).ceil().max(1.0) as usize; if l < 0.2 { continue; } let d = [(w[1][0] - w[0][0]) / l, (w[1][1] - w[0][1]) / l];
            for i in 0..k { let p = |j: usize| { let t = j as f32 / k as f32; [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t] }; let (a, b) = (p(i), p(i + 1)); let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                let on = surface(&out.rasters, mid[0], mid[1]); if on == 0 || c.wells.iter().any(|w| (w.x - mid[0]).abs() < 12.0 && w.takes(mid[0], mid[1], len(a, b) * 0.5)) || gate.is_some_and(|g| (g[0] - mid[0]).hypot(g[1] - mid[1]) < 3.4) || (kind == 3 && [-0.5, 0.5].iter().any(|s| out.roofs.iter().any(|r| r.1.len() > 2 && (r.1[0][0] - mid[0]).abs() < 120.0 && (r.1[0][1] - mid[1]).abs() < 120.0 && inside(&r.1, mid[0] - d[1] * s, mid[1] + d[0] * s)))) { continue; }
                out.solid.push([a[0], a[1], b[0], b[1]]); let (ga, gb) = (c.land.height(a[0], a[1]), c.land.height(b[0], b[1])); let nr = [d[1], -d[0]]; let len = l / k as f32;
                let mut face = |s: f32, y0: f32, y1: f32, col: [f32; 3], fl: u32, soft: bool| { let e = out.walls.0.len() as u32; let f = if s < 0.0 { -1.0 } else { 1.0 }; for (p, g, u, y) in [(a, ga, 0.0, y0), (b, gb, len, y0), (b, gb, len, y1), (a, ga, 0.0, y1)] { out.walls.0.push(W { pos: [p[0] + nr[0] * s - o[0], g + y, p[1] + nr[1] * s - o[1]], nm: nm([nr[0] * f, 0.0, nr[1] * f], 0), uv: [u + i as f32 * len, y - y0], size: [if soft { len } else { 60.0 }, if soft { y1 - y0 } else { 6.0 }], col: rgba(col, fl as f32 / 255.0 + 0.001), par: 0 }); } fine.extend([e, e + 1, e + 2, e, e + 2, e + 3]); };
                let plaster = [[0.52, 0.47, 0.38], [0.45, 0.40, 0.33], [0.60, 0.56, 0.47], [0.38, 0.22, 0.15]][(hash(sd, 3) * 3.99) as usize]; let iron = [0.03, 0.045, 0.035]; let fl = if hash(sd, 4) < 0.4 { ASHLAR } else { PLASTER };
                match kind { 0 => { for s in [-0.13, 0.13] { face(s, -0.5, 2.1, plaster, fl, false); } } 1 => face(0.0, 0.05, 1.75, iron, RAIL | 6, true), 3 => { for s in [-0.13, 0.13] { face(s, -0.5, 0.65, plaster, fl, false); } face(0.0, 0.65, 2.1, iron, RAIL | 6, true); } _ => {} }
                if kind == 0 && len > 2.0 && hash(mid[0] as i32, mid[1] as i32 * 3) < if c.net.nearest(mid[0], mid[1], 9.0, 9).is_some() { 0.3 } else { 0.1 } { // what climbs over from the garden
                    if let Some(m) = c.names.of(c.flora.climber(mid[0], mid[1])) { let s = if hash(mid[0] as i32, 5) < 0.5 { 1.0 } else { -1.0 }; let n = [nr[0] * s, nr[1] * s]; if surface(&out.rasters, mid[0] + n[0], mid[1] + n[1]) > 0 { out.puts.push(crate::cell::Put { model: m, inst: crate::models::Inst { pos: [mid[0] + n[0] * 0.19, c.land.height(mid[0], mid[1]), mid[1] + n[1] * 0.19], yaw: n[0].atan2(-n[1]), sx: 0.85, sy: 0.84, tint: rgba([0.62, 0.64, 0.58], 0.5), phase: hash(mid[0] as i32, 9) } }); } } }
                if kind == 0 || kind == 3 { let y = if kind == 0 { 2.1 } else { 0.65 }; let e = out.walls.0.len() as u32; for (p, g, s) in [(a, ga, -0.17), (b, gb, -0.17), (b, gb, 0.17), (a, ga, 0.17)] { out.walls.0.push(W { pos: [p[0] + nr[0] * s - o[0], g + y + 0.01, p[1] + nr[1] * s - o[1]], nm: nm([0.0, 1.0, 0.0], 0), uv: [0.0; 2], size: [1.0; 2], col: rgba(plaster.map(|v| v * 0.85 + 0.04), FLAT as f32 / 255.0 + 0.001), par: 0 }); } fine.extend([e, e + 1, e + 2, e, e + 2, e + 3]); }
                if kind == 2 { for (s, t, y0, y1, nn) in [(-0.4, -0.4, 0.0, 1.45, [-nr[0], 0.2, -nr[1]]), (0.4, 0.4, 0.0, 1.45, [nr[0], 0.2, nr[1]]), (-0.4, 0.4, 1.45, 1.45, [0.0, 1.0, 0.0])] { let e = m.v.len() as u32; let top = s != t; let q = if top { [(a, ga, s, y0), (b, gb, s, y0), (b, gb, t, y1), (a, ga, t, y1)] } else { [(a, ga, s, y0), (b, gb, s, y0), (b, gb, s, y1), (a, ga, s, y1)] }; for (p, g, s, y) in q { m.v.push(V { pos: [p[0] + nr[0] * s - o[0], g + y, p[1] + nr[1] * s - o[1]], nm: nm(nn, 12), col: rgba([0.075, 0.12, 0.03], 0.55 + 0.4 * (y / 1.45)), uv: 0 }); } m.i.extend([e, e + 1, e + 2, e, e + 2, e + 3]); } }
            }
        }
    }
    out.fine += fine.len() as u32; out.walls.1.extend(fine);
}
