// The roads below the street: cuttings that lie open, and tunnels. Written by bake/below.py; here they join the streets, and answer how high the ground is for whoever is down there.
use crate::world::{seg_dist, Grid, Hit, Key, Land, Net, CELL};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// One road. y: its height at every point; deep: how far that is under the land; side: from the middle to the left rim, mitred.
pub struct Low { pub e: u32, pub pts: Vec<[f32; 2]>, pub y: Vec<f32>, pub deep: Vec<f32>, pub s: Vec<f32>, pub side: Vec<[f32; 2]>, pub roof: Vec<bool>, pub lit: Vec<bool>, pub w: f32, pub one: bool, pub tunnel: bool }
/// A place on such a road: margin is how far it lies inside the rim; (nx, nz) leads from the middle to it.
#[derive(Clone, Copy)] pub struct On { pub y: f32, pub deep: f32, pub margin: f32, pub roof: bool, pub road: u32, pub k: u32, pub t: f32, pub nx: f32, pub nz: f32, pub inner: bool }
/// Everything below. level: how high the player is; under: whether that is down here.
pub struct Below { pub roads: Vec<Low>, of: HashMap<u32, u32>, grid: Grid<(u32, u32)>, by: HashMap<Key, Vec<(u32, u32)>>, level: AtomicU32, under: AtomicBool }
pub const HIGH: f32 = 4.75;

impl Default for Below { fn default() -> Self { Below { roads: Vec::new(), of: HashMap::new(), grid: Grid::new(24.0), by: HashMap::new(), level: AtomicU32::new(0), under: AtomicBool::new(false) } } }
impl Below {
    /// Reads the file and adds its tunnels to the streets, after all the streets there are, so that no number changes.
    pub fn load(path: &str, net: &mut Net, land: &mut Land) -> Result<Below, String> {
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?).map_err(|e| format!("{path}: {e}"))?; let int = |v: &serde_json::Value| v.as_i64().unwrap_or(-1);
        if int(&j["net"]) != net.n as i64 || int(&j["nodes"]) != net.adj.len() as i64 { return Err(format!("{path} belongs to other streets. Run: python3 volta-rs/bake/below.py (see its first lines)")); }
        let moved: Vec<i64> = j["land"].as_array().into_iter().flatten().map(int).collect(); for m in moved.chunks_exact(2) { land.shift(m[0] as usize, m[1] as f32 / 64.0); } // the ground under wide roads, made even
        let land = &*land; let mut out = Below::default(); let name0 = net.names.len() as u32 + 1; for n in j["names"].as_array().into_iter().flatten() { net.names.push(n.as_str().unwrap_or("").into()); } net.adj.resize(net.adj.len() + j["new"].as_array().map_or(0, |a| a.len()), Vec::new()); let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        for r in j["roads"].as_array().into_iter().flatten() {
            let xy: Vec<f32> = r["xy"].as_array().into_iter().flatten().map(f).collect(); let pts: Vec<[f32; 2]> = xy.chunks_exact(2).map(|p| [p[0], p[1]]).collect(); let y: Vec<f32> = r["y"].as_array().into_iter().flatten().map(f).collect(); if pts.len() < 2 || y.len() != pts.len() { continue; } let at: Vec<bool> = r["cover"].as_str().unwrap_or("").chars().map(|c| c == '1').collect(); let mut s = vec![0.0f32]; for q in pts.windows(2) { s.push(s.last().unwrap() + (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1])); }
            let roof: Vec<bool> = at.windows(2).map(|c| c[0] && c[1]).collect(); let mut lit = roof.clone(); let mut k = 0; while k < roof.len() { let mut e = k; while e < roof.len() && roof[e] == roof[k] { e += 1; } if roof[k] && s[e] - s[k] < 45.0 && !(k == 0 || e == roof.len()) { lit[k..e].fill(false); } k = e.max(k + 1); }
            let w = f(&r["w"]); let tunnel = int(&r["e"]) < 0; let one; let e = if tunnel { let e = net.n as u32; one = int(&r["one"]) == 1; net.n += 1; let (a, b) = (int(&r["a"]) as u32, int(&r["b"]) as u32); net.a.push(a); net.b.push(b); let name = &j["names"][int(&r["name"]) as usize]; net.name.push(if name.as_str().unwrap_or("").is_empty() { 0 } else { name0 + int(&r["name"]) as u32 }); net.rank.push(int(&r["rank"]) as u8); net.one.push(one); net.w.push(w); net.speed.push(f(&r["speed"]).max(20.0) / 3.6); net.pts.push(pts.clone()); net.len.push(*s.last().unwrap()); net.parked.push(0); net.fast.push(true); net.adj[a as usize].push(e); if a != b { net.adj[b as usize].push(e); } e } else { let e = int(&r["e"]) as u32; one = net.one[e as usize]; e };
            let deep = pts.iter().zip(&y).map(|(p, y)| (land.height(p[0], p[1]) - y).max(0.0)).collect(); out.of.insert(e, out.roads.len() as u32); out.roads.push(Low { e, side: Vec::new(), pts, y, deep, s, roof, lit, w, one, tunnel });
        }
        // the rims of roads that go on into each other meet
        let mut ends: HashMap<u32, Vec<(usize, bool, [f32; 2])>> = HashMap::new(); for (i, r) in out.roads.iter().enumerate() { let n = r.pts.len(); for (first, v) in [(true, net.a[r.e as usize]), (false, net.b[r.e as usize])] { let (p, q) = if first { (r.pts[0], r.pts[1]) } else { (r.pts[n - 1], r.pts[n - 2]) }; let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-3); ends.entry(v).or_default().push((i, first, [(q[0] - p[0]) / l, (q[1] - p[1]) / l])); } }
        let mut sides = Vec::new(); for (i, r) in out.roads.iter().enumerate() { let n = r.pts.len(); let d: Vec<[f32; 2]> = r.pts.windows(2).map(|q| { let l = (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1]).max(1e-3); [(q[1][0] - q[0][0]) / l, (q[1][1] - q[0][1]) / l] }).collect(); let on = |first: bool| { let v = if first { net.a[r.e as usize] } else { net.b[r.e as usize] }; let l = &ends[&v]; let me = l.iter().find(|q| q.0 == i && q.1 == first)?.2; l.iter().filter(|q| !(q.0 == i && q.1 == first)).map(|q| q.2).map(|q| (q[0] * me[0] + q[1] * me[1], q)).filter(|q| q.0 < -0.7).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| if first { [-q.1[0], -q.1[1]] } else { q.1 }) };
            sides.push((0..n).map(|k| { let a = if k > 0 { d[k - 1] } else { on(true).unwrap_or(d[0]) }; let b = if k + 1 < n { d[k] } else { on(false).unwrap_or(d[n - 2]) }; let m = [a[0] + b[0], a[1] + b[1]]; let l = m[0].hypot(m[1]).max(1e-3); let m = [m[0] / l, m[1] / l]; let c = (m[0] * b[0] + m[1] * b[1]).max(0.6); [m[1] * r.w * 0.5 / c, -m[0] * r.w * 0.5 / c] }).collect::<Vec<_>>()); }
        for (r, s) in out.roads.iter_mut().zip(sides) { r.side = s; }
        for (i, r) in out.roads.iter().enumerate() { for k in 0..r.pts.len() - 1 { if r.deep[k].max(r.deep[k + 1]) < 0.04 { continue; } let (a, b) = (r.pts[k], r.pts[k + 1]); let h = r.w * 0.5; out.grid.add((0, 0), (i as u32, k as u32), a[0].min(b[0]) - h, a[1].min(b[1]) - h, a[0].max(b[0]) + h, a[1].max(b[1]) + h); let f = |v: f32| (v / CELL).floor() as i32; out.by.entry((f((a[0] + b[0]) / 2.0), f((a[1] + b[1]) / 2.0))).or_default().push((i as u32, k as u32)); } } Ok(out)
    }
    pub fn level(&self) -> f32 { f32::from_bits(self.level.load(Relaxed)) }
    pub fn under(&self) -> bool { self.under.load(Relaxed) }
    /// Says how high the player is, and how high the land is there.
    pub fn stand(&self, y: f32, land: f32) { self.level.store(y.to_bits(), Relaxed); self.under.store(y < land - 0.35, Relaxed); }
    pub fn here(&self, k: Key) -> &[(u32, u32)] { self.by.get(&k).map_or(&[], |l| l) }
    /// Every road that passes under (or lies open at) a place, up to `out` metres beside it.
    pub fn each(&self, x: f32, z: f32, out: f32, mut f: impl FnMut(On)) {
        if self.roads.is_empty() { return; } self.grid.near(x, z, out.max(0.1), |(i, k)| { let r = &self.roads[i as usize]; let k = k as usize; let (a, b) = (r.pts[k], r.pts[k + 1]); let (dx, dz) = (b[0] - a[0], b[1] - a[1]); let u = ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6); let t = u.clamp(0.0, 1.0); let (d, nx, nz) = seg_dist(x, z, a, b); let margin = r.w * 0.5 - d; if margin < -out { return; } f(On { y: r.y[k] + (r.y[k + 1] - r.y[k]) * t, deep: r.deep[k] + (r.deep[k + 1] - r.deep[k]) * t, margin, roof: r.roof[k], road: i, k: k as u32, t, nx, nz, inner: (-0.001..=1.001).contains(&u) }); });
    }
    /// The ground at a place for somebody who is at the height y0; land: how high the land is there. A road that lies open takes the land away.
    pub fn floor(&self, x: f32, z: f32, land: f32, y0: f32) -> f32 {
        let mut l: [(f32, f32); 12] = [(0.0, 0.0); 12]; let mut n = 0; let mut open = false; self.each(x, z, 0.0, |o| { if o.margin <= 0.0 { return; } open |= !o.roof && o.inner && o.margin > 0.3; if n < 12 { l[n] = (o.y, o.margin); n += 1; } }); if n == 0 { return land; }
        let cost = |y: f32| (y - y0).abs() + if y > y0 + 1.7 { 50.0 } else { 0.0 }; let mut best = if open { f32::MAX } else { land }; let mut c = if open { f32::MAX } else { cost(land) }; for q in &l[..n] { if cost(q.0) < c { c = cost(q.0); best = q.0; } } if !open && best == land { return land; } let (mut s, mut w) = (0.0, 0.0); for q in &l[..n] { if (q.0 - best).abs() < 1.2 { let k = q.1 * q.1 + 1e-4; s += q.0 * k; w += k; } } s / w
    }
    /// The same for whoever belongs to the street: down only where the road lies open.
    pub fn open(&self, x: f32, z: f32, land: f32) -> f32 { let mut b = (0.0f32, land); self.each(x, z, 0.0, |o| if !o.roof && o.inner && o.margin > b.0 { b = (o.margin, o.y); }); b.1 }
    /// The hole in the land where roads lie open, as quads with their corners in order.
    pub fn holes(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<[[f32; 2]; 4]> { let mut l = Vec::new(); for r in &self.roads { for k in 0..r.pts.len() - 1 { if r.roof[k] || r.deep[k].max(r.deep[k + 1]) < 0.06 { continue; } let q = r.quad(k); if q.iter().all(|p| p[0] < x0) || q.iter().all(|p| p[0] > x1) || q.iter().all(|p| p[1] < z0) || q.iter().all(|p| p[1] > z1) { continue; } l.push(q); } } l }
    /// The same for roads that reach below a height, under roofs too.
    pub fn sunk(&self, y: f32) -> Vec<[[f32; 2]; 4]> { let mut l = Vec::new(); for r in &self.roads { for k in 0..r.pts.len() - 1 { if r.y[k].min(r.y[k + 1]) < y && (!r.roof[k] || r.y[k].max(r.y[k + 1]) + HIGH + 0.05 > crate::world::WATER) { l.push(r.quad(k)); } } } l }
    /// Keeps somebody down here between the walls.
    pub fn hold(&self, p: &mut [f32; 2], r: f32) -> Option<Hit> {
        let y = self.level(); let mut b: Option<On> = None; self.each(p[0], p[1], 6.0, |o| if (o.y - y).abs() < 2.6 && b.is_none_or(|b| o.margin > b.margin) { b = Some(o); }); let o = b?; if o.margin >= r || o.deep < 0.5 { return None; } let k = (r - o.margin).min(r + 6.0); p[0] -= o.nx * k; p[1] -= o.nz * k; Some(Hit { nx: -o.nx, nz: -o.nz })
    }
    /// Keeps somebody in the street from falling into an open road; whoever is on a road of their own beside it stays there.
    pub fn fence(&self, p: &mut [f32; 2], r: f32) -> Option<Hit> {
        let level = self.level(); let mut own = false; self.each(p[0], p[1], 0.0, |o| own |= !o.roof && o.margin > r && (o.y - level).abs() < 0.6); if own { return None; } let mut b: Option<(f32, [f32; 2])> = None; self.each(p[0], p[1], r + 0.2, |o| { if o.roof || !o.inner || o.deep < 0.75 || (o.y - level).abs() < 1.1 { return; } let q = &self.roads[o.road as usize]; let k = o.k as usize; let l = q.s[k + 1] - q.s[k]; let d = [(q.pts[k + 1][0] - q.pts[k][0]) / l, (q.pts[k + 1][1] - q.pts[k][1]) / l]; let mut m = (o.margin + r + 0.2, [o.nx, o.nz]); if (k == 0 || q.roof[k - 1]) && o.t * l + 0.05 < m.0 { m = (o.t * l + 0.05, [-d[0], -d[1]]); } if (k + 2 >= q.pts.len() || q.roof[k + 1]) && (1.0 - o.t) * l + 0.05 < m.0 { m = ((1.0 - o.t) * l + 0.05, d); } if b.is_none_or(|b| m.0 > b.0) { b = Some(m); } });
        let (m, n) = b?; p[0] += n[0] * m; p[1] += n[1] * m; Some(Hit { nx: n[0], nz: n[1] })
    }
    /// How high an edge of the streets is at s metres along it, and how far under the land. None: it lies on the land.
    pub fn on(&self, e: u32, s: f32) -> Option<(f32, f32, bool)> { let r = &self.roads[*self.of.get(&e)? as usize]; let k = r.s.partition_point(|v| *v < s).clamp(1, r.s.len() - 1); let t = ((s - r.s[k - 1]) / (r.s[k] - r.s[k - 1]).max(1e-3)).clamp(0.0, 1.0); Some((r.y[k - 1] + (r.y[k] - r.y[k - 1]) * t, r.deep[k - 1] + (r.deep[k] - r.deep[k - 1]) * t, r.roof[k - 1])) }
    /// The asphalt one sees at a place, for something on wheels that is about as high as y: the highest of the roads that lie there.
    pub fn top(&self, x: f32, z: f32, land: f32, y: f32) -> f32 { let mut b = f32::MIN; let mut open = false; self.each(x, z, 0.0, |o| if o.inner && o.margin > 0.0 { open |= !o.roof && o.deep > 0.06; if (o.y - y).abs() < 1.6 { b = b.max(o.y); } }); if b == f32::MIN || !open && (land - y).abs() < 1.6 { land.max(b) } else { b } }
    /// Whether a place lies on an open road that is under the land, or by less than `out` from it.
    pub fn cut(&self, x: f32, z: f32, out: f32) -> bool { let mut f = false; self.each(x, z, out, |o| f |= !o.roof && o.deep > 0.3); f }
    pub fn tunnel(&self, e: u32) -> bool { self.of.get(&e).is_some_and(|r| self.roads[*r as usize].tunnel) }
    /// The road below that is nearest to a place at the player's height: its edge and the metres along it.
    pub fn edge(&self, x: f32, z: f32, r: f32) -> Option<(u32, f32)> { let y = self.level(); let mut b: Option<(f32, u32, f32)> = None; self.each(x, z, r, |o| { let c = (o.y - y).abs() * 2.0 - o.margin; if b.is_none_or(|b| c < b.0) { let q = &self.roads[o.road as usize]; let k = o.k as usize; b = Some((c, q.e, q.s[k] + (q.s[k + 1] - q.s[k]) * o.t)); } }); b.map(|b| (b.1, b.2)) }
    /// Whether a spot in the air is under a roof, and whether lamps burn there.
    pub fn roofed(&self, x: f32, y: f32, z: f32) -> Option<bool> { let mut b = None; self.each(x, z, 0.0, |o| if o.roof && y > o.y - 0.5 && y < o.y + HIGH + 0.4 { let l = self.roads[o.road as usize].lit[o.k as usize]; b = Some(l || b == Some(true)); }); b }
    /// The lamps under the roofs near a spot.
    pub fn lamps(&self, x: f32, y: f32, z: f32, out: &mut Vec<(f32, [f32; 3])>) { let mut seen = std::collections::HashSet::new(); self.each(x, z, 45.0, |o| { if !seen.insert((o.road, o.k)) { return; } let r = &self.roads[o.road as usize]; let k = o.k as usize; if !r.lit[k] { return; } let mut m = (r.s[k] / 9.0).ceil() * 9.0; while m < r.s[k + 1] { let t = (m - r.s[k]) / (r.s[k + 1] - r.s[k]); let p = [r.pts[k][0] + (r.pts[k + 1][0] - r.pts[k][0]) * t, r.y[k] + (r.y[k + 1] - r.y[k]) * t + HIGH - 0.35, r.pts[k][1] + (r.pts[k + 1][1] - r.pts[k][1]) * t]; if (p[1] - y).abs() < 9.0 { out.push(((p[0] - x).hypot(p[2] - z), p)); } m += 9.0; } }); }
}
impl Low { pub fn rim(&self, k: usize, side: f32) -> [f32; 2] { [self.pts[k][0] + self.side[k][0] * side, self.pts[k][1] + self.side[k][1] * side] } pub fn quad(&self, k: usize) -> [[f32; 2]; 4] { [self.rim(k, 1.0), self.rim(k + 1, 1.0), self.rim(k + 1, -1.0), self.rim(k, -1.0)] } }

#[cfg(test)]
mod tests {
    use super::*;
    /// Goes along every tunnel, from the street before it to the street behind it, and must stay on its floor and between its walls. Slip roads overlap the road they leave, which pushes a little.
    #[test]
    fn every_tunnel_leads_through() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../public/data"); let mut net = Net::load(dir).unwrap(); let mut land = Land::load(&format!("{dir}/land.json")).unwrap(); let b = Below::load(concat!(env!("CARGO_MANIFEST_DIR"), "/data/below.json"), &mut net, &mut land).unwrap(); let mut bad = Vec::new(); let mut all = 0;
        for r in &b.roads { let (mut off, mut push) = (0.0f32, 0.0f32); all += 1; let mut at = r.pts[0]; b.stand(r.y[0], r.y[0] + r.deep[0]); for k in 0..r.pts.len() - 1 { for q in 0..8 { let t = q as f32 / 8.0; let (x, z) = (r.pts[k][0] + (r.pts[k + 1][0] - r.pts[k][0]) * t, r.pts[k][1] + (r.pts[k + 1][1] - r.pts[k][1]) * t); let g = land.height(x, z); let y = b.floor(x, z, g, b.level()); let want = r.y[k] + (r.y[k + 1] - r.y[k]) * t; if (y - want).abs() > off { off = (y - want).abs(); at = [x, z]; } b.stand(y, g); let mut p = [x, z]; if b.under() { b.hold(&mut p, 0.9); } else { b.fence(&mut p, 0.9); } let d = (p[0] - x).hypot(p[1] - z); if d > push { push = d; if push > 1.5 { at = [x, z]; } } } } if off > 1.0 || push > 1.5 { bad.push(format!("{} {} at {:.1},{:.1}: {off:.1} m off, pushed {push:.1} m", if r.tunnel { "tunnel" } else { "road" }, r.e, at[0], at[1])); } }
        assert!(bad.is_empty(), "{} of {all}:\n{}", bad.len(), bad.join("\n"));
    }
}
