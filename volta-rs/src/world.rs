// The lie of the land (src/land-grid.js) and the street network with everything solid in it (src/streets.js).
use crate::pack::{b64, Pack};
use std::collections::HashMap;
use std::io::Read;

pub const CELL: f32 = 512.0;
pub const KERB: f32 = 0.12;
pub const WATER: f32 = -1.7;
pub type Key = (i32, i32);

pub fn cell_of(v: f32) -> i32 { (v / CELL).floor() as i32 }
/// hash() of src/data.js in spirit: an even number from 0 to 1 that is the same on every run.
pub fn hash(a: i32, b: i32) -> f32 {
    let mut h = (a.wrapping_mul(374761393)).wrapping_add(b.wrapping_mul(668265263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f32 / 4294967296.0
}

/// Things by place. `tag` is the cell they came with, so that they can leave with it.
pub struct Grid<T> { c: f32, m: HashMap<Key, Vec<(Key, T)>> }
impl<T: Copy> Grid<T> {
    pub fn new(c: f32) -> Self { Grid { c, m: HashMap::new() } }
    pub fn add(&mut self, tag: Key, v: T, x1: f32, z1: f32, x2: f32, z2: f32) {
        let f = |v: f32| (v / self.c).floor() as i32;
        for i in f(x1.min(x2))..=f(x1.max(x2)) { for j in f(z1.min(z2))..=f(z1.max(z2)) { self.m.entry((i, j)).or_default().push((tag, v)); } }
    }
    pub fn near(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(T)) {
        let q = |v: f32| (v / self.c).floor() as i32;
        for i in q(x - r)..=q(x + r) { for j in q(z - r)..=q(z + r) { if let Some(a) = self.m.get(&(i, j)) { for (_, v) in a { f(*v); } } } }
    }
    pub fn drop_near(&mut self, x: f32, z: f32, f: impl Fn(&T) -> bool) { let (i, j) = ((x / self.c).floor() as i32, (z / self.c).floor() as i32); for a in i - 1..=i + 1 { for b in j - 1..=j + 1 { if let Some(v) = self.m.get_mut(&(a, b)) { v.retain(|q| !f(&q.1)); } } } }
    pub fn drop_tag(&mut self, tag: Key) { self.m.retain(|_, v| { v.retain(|q| q.0 != tag); !v.is_empty() }); }
}

// ---------- the land
pub struct Land { pub x0: f32, pub z0: f32, pub step: f32, pub nx: usize, pub nz: usize, h: Vec<f32>, /** the roads under it */ pub low: std::sync::Arc<crate::below::Below> }
impl Land {
    pub fn load(path: &str) -> Result<Land, String> {
        let f: serde_json::Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?).map_err(|e| e.to_string())?;
        let mut d = Vec::new();
        flate2::read::ZlibDecoder::new(&b64(f["h"].as_str().ok_or("land: no heights")?)[..]).read_to_end(&mut d).map_err(|e| e.to_string())?;
        let mut q: Vec<u16> = bytemuck::pod_collect_to_vec(&d);
        let n = |k: &str| f[k].as_f64().unwrap_or(0.0);
        let (nx, nz) = (n("nx") as usize, n("nz") as usize);
        if q.len() != nx * nz { return Err("land: not the file this game knows".into()); }
        for k in 1..q.len() { q[k] = q[k].wrapping_add(if k % nx > 0 { q[k - 1] } else { q[k - nx] }); }
        Ok(Land { x0: n("x0") as f32, z0: n("z0") as f32, step: n("step") as f32, nx, nz, h: q.iter().map(|&v| v as f32 / 64.0 - 20.0).collect(), low: Default::default() })
    }
    /// Takes the humps out of the streets: data/ground.json, by bake/ground.mjs.
    pub fn even(&mut self, path: &str) -> Result<(), String> {
        let f: serde_json::Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?).map_err(|e| format!("{path}: {e}"))?; let mut d = Vec::new();
        flate2::read::ZlibDecoder::new(&b64(f["d"].as_str().unwrap_or(""))[..]).read_to_end(&mut d).map_err(|e| format!("{path}: {e}"))?; if d.len() != self.h.len() * 2 { return Err(format!("{path} belongs to another land. Run: node volta-rs/bake/ground.mjs")); }
        for (h, m) in self.h.iter_mut().zip(d.chunks_exact(2)) { *h += i16::from_le_bytes([m[0], m[1]]) as f32 / 64.0; } Ok(())
    }
    pub fn node(&self, i: i32, j: i32) -> f32 { self.h[j.clamp(0, self.nz as i32 - 1) as usize * self.nx + i.clamp(0, self.nx as i32 - 1) as usize] }
    /// Each square is two flat triangles, cut from north-west to south-east, as in heightOf().
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let u = ((x - self.x0) / self.step).clamp(0.0, self.nx as f32 - 1.001);
        let v = ((z - self.z0) / self.step).clamp(0.0, self.nz as f32 - 1.001);
        let (i, j) = (u as usize, v as usize);
        let (p, q, k) = (u - i as f32, v - j as f32, j * self.nx + i);
        let (a, e) = (self.h[k], self.h[k + self.nx + 1]);
        if p > q { let m = self.h[k + 1]; a + (m - a) * p + (e - m) * q } else { let m = self.h[k + self.nx]; a + (m - a) * q + (e - m) * p }
    }
    /// The ground under the player, who may be on a road below the street.
    pub fn floor(&self, x: f32, z: f32) -> f32 { self.low.floor(x, z, self.height(x, z), self.low.level()) }
    /// The ground under those who belong to the street.
    pub fn open(&self, x: f32, z: f32) -> f32 { self.low.open(x, z, self.height(x, z)) }
    pub fn slope(&self, x: f32, z: f32, dx: f32, dz: f32, r: f32) -> f32 { (self.floor(x + dx * r, z + dz * r) - self.floor(x - dx * r, z - dz * r)) / (2.0 * r) }
    pub fn rise(&self, x: f32, z: f32, dx: f32, dz: f32, r: f32) -> f32 { (self.height(x + dx * r, z + dz * r) - self.height(x - dx * r, z - dz * r)) / (2.0 * r) }
    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        let (a, b) = (self.rise(x, z, 1.0, 0.0, 6.0), self.rise(x, z, 0.0, 1.0, 6.0));
        let l = (a * a + b * b + 1.0).sqrt();
        [-a / l, 1.0 / l, -b / l]
    }
}

// ---------- the streets
#[derive(Clone, Copy)]
pub struct Seg { pub e: u32, pub a: [f32; 2], pub b: [f32; 2], pub l: f32, pub s: f32 }
#[derive(Clone, Copy, Default, Debug)]
pub struct Spot { pub x: f32, pub z: f32, pub dx: f32, pub dz: f32 }
#[derive(Clone, Copy)]
pub struct Near { pub e: u32, pub s: f32, pub at: Spot }
#[derive(Clone, Copy, Debug)]
pub struct Hit { pub nx: f32, pub nz: f32 }

/// What never changes while the game runs; the threads that build cells share it.
pub struct Net {
    pub names: Vec<String>, pub hoods: Vec<(f32, f32, String)>, pub n: usize, pub tile: f32,
    pub a: Vec<u32>, pub b: Vec<u32>, pub name: Vec<u32>, pub rank: Vec<u8>, pub one: Vec<bool>, pub w: Vec<f32>, pub speed: Vec<f32>,
    pub pts: Vec<Vec<[f32; 2]>>, pub len: Vec<f32>, pub adj: Vec<Vec<u32>>, pub segs: Vec<Seg>, pub grid: Grid<u32>,
    /// Traffic lights of an edge: metres along it, and which of the two phases.
    pub sig: HashMap<u32, Vec<(f32, u8)>>,
    /// Which sides of an edge have parked cars: bit 1 left, bit 2 right.
    pub parked: Vec<u8>,
    /// Ring roads and the like: nobody walks or cycles there.
    pub fast: Vec<bool>,
    /// How many edges lie in the street; those after them are tunnels.
    pub above: usize,
}

pub fn green_group(yaw: f32) -> u8 { ((yaw + std::f32::consts::FRAC_PI_4).sin().abs() > 0.7071) as u8 }
/// 0 red, 1 amber, 2 green, 3 red and amber.
pub fn light_state(g: u8, t: f64) -> u8 { let p = ((t + g as f64 * 17.0) % 34.0) as f32; if p < 13.0 { 2 } else if p < 16.0 { 1 } else if p > 32.5 { 3 } else { 0 } }

impl Net {
    pub fn load(dir: &str) -> Result<Net, String> {
        let p = Pack::read(&format!("{dir}/streets.json"))?;
        let e: Vec<i32> = p.get("edges");
        let n = e.len() / 8;
        let col = |k: usize| e.iter().skip(k).step_by(8).copied();
        let lines = p.lines("edge");
        let nodes = p.get::<f32>("nodes").len() / 2;
        let mut s = Net {
            names: p.head["names"].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default(),
            hoods: p.head["hoods"].as_array().map(|a| a.iter().map(|h| (h[0].as_f64().unwrap_or(0.0) as f32, h[1].as_f64().unwrap_or(0.0) as f32, h[2].as_str().unwrap_or("").into())).collect()).unwrap_or_default(),
            n, tile: p.head["tile"].as_f64().unwrap_or(256.0) as f32,
            a: col(0).map(|v| v as u32).collect(), b: col(1).map(|v| v as u32).collect(), name: col(2).map(|v| v as u32).collect(), rank: col(3).map(|v| v as u8).collect(), one: col(4).map(|v| v != 0).collect(),
            w: col(5).map(|v| v as f32 / 10.0).collect(), speed: col(7).map(|v| if v > 0 { v as f32 / 3.6 } else { 8.3 }).collect(),
            pts: (0..n).map(|i| lines.of(i)).collect(), len: Vec::with_capacity(n), adj: vec![Vec::new(); nodes], segs: Vec::new(), grid: Grid::new(24.0), sig: HashMap::new(), parked: vec![0; n], fast: { let f: Vec<u8> = p.get("nobike"); (0..n).map(|i| f.get(i).is_some_and(|v| *v > 0)).collect() }, above: n,
        };
        for i in 0..n {
            let mut at = 0.0;
            for q in s.pts[i].windows(2) {
                let l = (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1]);
                if l > 1e-3 { s.grid.add((0, 0), s.segs.len() as u32, q[0][0], q[0][1], q[1][0], q[1][1]); s.segs.push(Seg { e: i as u32, a: q[0], b: q[1], l, s: at }); }
                at += l;
            }
            s.len.push(at);
            s.adj[s.a[i] as usize].push(i as u32);
            if s.a[i] != s.b[i] { s.adj[s.b[i] as usize].push(i as u32); }
        }
        for q in p.get::<f32>("signals").chunks_exact(4) {
            let e = q[3] as u32;
            if e as usize >= n { continue; }
            let at = s.along(e, q[0], q[1]);
            s.sig.entry(e).or_default().push((at, green_group(q[2])));
        }
        if let Some(j) = std::fs::read(format!("{dir}/parked.json")).ok().and_then(|t| serde_json::from_slice::<serde_json::Value>(&t).ok()) {
            for r in j["rows"].as_array().into_iter().flatten() { let e = r[0].as_u64().unwrap_or(0) as usize; if e < n { s.parked[e] |= if r[1].as_i64().unwrap_or(1) > 0 { 2 } else { 1 }; } }
        }
        Ok(s)
    }
    pub fn along(&self, e: u32, x: f32, z: f32) -> f32 {
        let (mut s, mut best, mut bd) = (0.0, 0.0, f32::MAX);
        for q in self.pts[e as usize].windows(2) {
            let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
            let l = dx.hypot(dz).max(1e-6);
            let t = (((x - q[0][0]) * dx + (z - q[0][1]) * dz) / (l * l)).clamp(0.0, 1.0);
            let d = (q[0][0] + dx * t - x).hypot(q[0][1] + dz * t - z);
            if d < bd { bd = d; best = s + t * l; }
            s += l;
        }
        best
    }
    pub fn at(&self, e: u32, mut s: f32) -> Spot {
        let p = &self.pts[e as usize];
        for (k, q) in p.windows(2).enumerate() {
            let (dx, dz) = (q[1][0] - q[0][0], q[1][1] - q[0][1]);
            let l = dx.hypot(dz);
            if s <= l || k + 2 == p.len() {
                let t = if l > 0.0 { (s / l).min(1.2) } else { 0.0 };
                return Spot { x: q[0][0] + dx * t, z: q[0][1] + dz * t, dx: if l > 0.0 { dx / l } else { 1.0 }, dz: if l > 0.0 { dz / l } else { 0.0 } };
            }
            s -= l;
        }
        Spot { x: p[0][0], z: p[0][1], dx: 1.0, dz: 0.0 }
    }
    pub fn nearest(&self, x: f32, z: f32, r: f32, max: u8) -> Option<Near> { self.nearest_in(x, z, r, 0, max) }
    pub fn nearest_in(&self, x: f32, z: f32, r: f32, min: u8, max: u8) -> Option<Near> {
        let (mut b, mut bd) = (None, r);
        self.grid.near(x, z, r, |i| {
            let g = self.segs[i as usize];
            let k = self.rank[g.e as usize]; if k > max || k < min { return; }
            let (dx, dz) = (g.b[0] - g.a[0], g.b[1] - g.a[1]);
            let t = (((x - g.a[0]) * dx + (z - g.a[1]) * dz) / (g.l * g.l)).clamp(0.0, 1.0);
            let (px, pz) = (g.a[0] + dx * t, g.a[1] + dz * t);
            let d = (px - x).hypot(pz - z);
            if d < bd { bd = d; b = Some(Near { e: g.e, s: g.s + t * g.l, at: Spot { x: px, z: pz, dx: dx / g.l, dz: dz / g.l } }); }
        });
        b
    }
    pub fn hood(&self, x: f32, z: f32) -> String { self.hoods.iter().min_by(|a, b| (a.0 - x).hypot(a.1 - z).total_cmp(&(b.0 - x).hypot(b.1 - z))).map(|h| h.2.clone()).unwrap_or_default() }
    pub fn street_name(&self, x: f32, z: f32) -> (String, String) {
        let (mut nm, mut bd) = (0, 26.0);
        self.grid.near(x, z, 26.0, |i| {
            let g = self.segs[i as usize];
            let q = self.name[g.e as usize];
            if q == 0 { return; }
            let d = (seg_dist(x, z, g.a, g.b).0 - self.w[g.e as usize] / 2.0 + 0.5).max(0.0);
            if d < bd { bd = d; nm = q; }
        });
        let hood = self.hood(x, z);
        (if nm > 0 { self.names.get(nm as usize - 1).cloned().unwrap_or_default() } else { String::new() }, hood)
    }
}

/// Distance to a segment, and the direction from it to the point.
pub fn seg_dist(x: f32, z: f32, a: [f32; 2], b: [f32; 2]) -> (f32, f32, f32) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0.0, 1.0);
    let (qx, qz) = (x - a[0] - dx * t, z - a[1] - dz * t);
    let d = qx.hypot(qz);
    (d, qx / d.max(1e-6), qz / d.max(1e-6))
}

/// The streets with what stands in the window of cells: walls, posts and what lies underfoot.
pub struct Streets { pub net: std::sync::Arc<Net>, pub walls: Grid<[f32; 4]>, pub posts: Grid<[f32; 3]>, pub rasters: HashMap<Key, Vec<i8>>, /** tram platforms: a spot on the rails, which way they run, the side one waits on */ pub halts: HashMap<(i32, i32), Vec<[f32; 5]>>, /** ways down to the metro, by squares of 64 m */ pub wells: HashMap<(i32, i32), Vec<crate::metro::Well>>, /** treads of the stairs, by squares of 8 m */ pub stairs: HashMap<(i32, i32), Vec<(crate::steps::Tread, Key)>>, pub land: Option<std::sync::Arc<Land>>, /** the houses that touch each 8 m square: outline and yards */ pub homes: HashMap<(i32, i32), Vec<(std::sync::Arc<Vec<Vec<[f32; 2]>>>, Key)>>, pub low: std::sync::Arc<crate::below::Below>, pub woods: std::sync::Arc<crate::wood::Woods> }
impl Streets {
    pub fn new(net: std::sync::Arc<Net>) -> Self { Streets { net, walls: Grid::new(12.0), posts: Grid::new(12.0), rasters: HashMap::new(), halts: HashMap::new(), wells: HashMap::new(), stairs: HashMap::new(), land: None, homes: HashMap::new(), low: Default::default(), woods: Default::default() } }
    /// 0 road, 1 pavement, 2 grass, 3 gravel, 4 sand, -1 nothing.
    pub fn surface(&self, x: f32, z: f32) -> i8 {
        if self.low.under() { return 0; } self.lies(x, z)
    }
    /// Whether a place is inside a house.
    pub fn indoors(&self, x: f32, z: f32) -> bool { self.homes.get(&((x / 8.0).floor() as i32, (z / 8.0).floor() as i32)).is_some_and(|l| l.iter().any(|h| h.0.iter().filter(|r| crate::cell::inside(r, x, z)).count() % 2 == 1)) }
    pub fn house(&mut self, k: Key, h: Vec<Vec<[f32; 2]>>) { let Some(o) = h.first().filter(|o| o.len() > 2) else { return }; let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for q in o { for i in 0..2 { lo[i] = lo[i].min(q[i]); hi[i] = hi[i].max(q[i]); } } let h = std::sync::Arc::new(h); let f = |v: f32| (v / 8.0).floor() as i32; for i in f(lo[0])..=f(hi[0]) { for j in f(lo[1])..=f(hi[1]) { self.homes.entry((i, j)).or_default().push((h.clone(), k)); } } }
    /// The same, wherever the player is; -2 in a house.
    pub fn lies(&self, x: f32, z: f32) -> i8 {
        if self.indoors(x, z) { return -2; }
        let t = self.net.tile;
        let (tx, tz) = ((x / t).floor(), (z / t).floor());
        let Some(r) = self.rasters.get(&(tx as i32, tz as i32)) else { return -1 };
        r[(((z - tz * t) * 2.0) as usize).min(511) * 512 + (((x - tx * t) * 2.0) as usize).min(511)]
    }
    /// How high the ground lies above the land: the road is the land itself.
    /// How deep the steps of a metro entrance are under the street here.
    pub fn well(&self, x: f32, z: f32) -> Option<f32> { if self.low.under() { return None; } self.wells.get(&((x / 64.0).floor() as i32, (z / 64.0).floor() as i32))?.iter().find_map(|w| w.down(x, z)) }
    /// An entrance of the metro as something to walk round.
    pub fn entrance(&self, x: f32, z: f32, r: f32) -> Option<([f32; 2], [f32; 2])> { if self.low.under() { return None; } self.wells.get(&((x / 64.0).floor() as i32, (z / 64.0).floor() as i32))?.iter().find_map(|w| w.off(x, z, r)) }
    /// The rail beside somebody on the stairs of the metro, and its height over the street.
    pub fn rail(&self, x: f32, z: f32) -> Option<([f32; 2], f32)> { if self.low.under() { return None; } self.wells.get(&((x / 64.0).floor() as i32, (z / 64.0).floor() as i32))?.iter().find_map(|w| w.rail(x, z)) }
    /// How high the tread of a stair lies above the land here.
    pub fn stair(&self, x: f32, z: f32) -> Option<f32> { if self.low.under() { return None; } let l = self.stairs.get(&((x / 8.0).floor() as i32, (z / 8.0).floor() as i32))?; let h = l.iter().filter_map(|t| t.0.over(x, z)).fold(f32::MIN, f32::max); (h > f32::MIN).then(|| h - self.land.as_ref().map_or(h, |g| g.height(x, z))) }
    pub fn step(&self, x: f32, z: f32) -> f32 { if let Some(l) = self.halts.get(&((x / 64.0).floor() as i32, (z / 64.0).floor() as i32)) { if l.iter().any(|h| { let (dx, dz) = (x - h[0], z - h[1]); (dx * h[2] + dz * h[3]).abs() < 16.0 && (1.53..4.03).contains(&((-dx * h[3] + dz * h[2]) * h[4])) }) { return crate::tram::DECK; } } if let Some(d) = self.well(x, z) { return KERB - d; } let g = if self.surface(x, z) == 0 { 0.0 } else { KERB }; self.stair(x, z).map_or(g, |h| h.max(g)) }
    pub fn resolve(&self, p: &mut [f32; 2], r: f32) -> Option<Hit> {
        if self.low.under() { return self.low.hold(p, r); } self.block(p, r)
    }
    /// Whether a place belongs to a ring road: its asphalt, or the cutting it lies in.
    pub fn quick(&self, x: f32, z: f32) -> bool {
        if self.low.cut(x, z, 0.4) { return true; } if self.lies(x, z) > 0 { return false; } let n = &self.net; let mut f = false;
        n.grid.near(x, z, 14.0, |i| { if f { return; } let q = &n.segs[i as usize]; let e = q.e as usize; if !n.fast[e] || n.rank[e] > 1 || seg_dist(x, z, q.a, q.b).0 > n.w[e] / 2.0 + 0.2 { return; } let t = (((x - q.a[0]) * (q.b[0] - q.a[0]) + (z - q.a[1]) * (q.b[1] - q.a[1])) / (q.l * q.l)).clamp(0.0, 1.0); f = !self.low.on(q.e, q.s + q.l * t).is_some_and(|l| l.2); }); f
    }
    /// Walls, trunks and railings, for whoever is in the street.
    pub fn block(&self, p: &mut [f32; 2], r: f32) -> Option<Hit> {
        let mut hit = self.low.fence(p, r);
        for _ in 0..2 {
            let (x, z) = (p[0], p[1]);
            self.walls.near(x, z, r, |w| {
                let (d, nx, nz) = seg_dist(p[0], p[1], [w[0], w[1]], [w[2], w[3]]);
                if d < r && d > 1e-5 { p[0] += nx * (r - d); p[1] += nz * (r - d); hit = Some(Hit { nx, nz }); }
            });
        }
        if hit.is_none() {
            let (x, z) = (p[0], p[1]);
            let mut trunk = |q: [f32; 3]| {
                let (dx, dz) = (p[0] - q[0], p[1] - q[1]);
                let (d, m) = (dx.hypot(dz), r * 0.7 + q[2]);
                if d < m && d > 1e-4 { p[0] += dx / d * (m - d); p[1] += dz / d * (m - d); hit = Some(Hit { nx: dx / d, nz: dz / d }); }
            };
            self.posts.near(x, z, r, &mut trunk); self.woods.near(x, z, 3.0, |t| trunk([t.x, t.z, 0.1 + t.h * 0.012]));
        }
        hit
    }
}
