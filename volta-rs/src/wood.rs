// The woods on the hills, tree by tree: public/data/woods.json knows one tree for every square of 5 m (src/green/woods.js reads the same bytes).
// Close by they stand as trees with scrub under them; further off a skin over their crowns, made with the cell.
use crate::models::{nm, rgba, V};
use crate::world::{hash, Key, Land, CELL};
use std::io::Read;

pub const CANOPY: u32 = 26; /// how far trees stand as trees; the shader cuts the skin at the same distance
pub const NEAR: f32 = 150.0;
#[derive(Default)]
pub struct Woods { pub x0: f32, pub z0: f32, pub step: f32, pub nx: i32, pub nz: i32, a: Vec<[u8; 4]> }
pub struct Tree { pub x: f32, pub z: f32, pub h: f32, pub kind: usize, pub c: f32 }
/// Radius of a crown by kind: a + b * height, at most c.
const CROWN: [[f32; 3]; 7] = [[0.0; 3], [1.6, 0.17, 4.1], [1.7, 0.2, 4.2], [1.7, 0.2, 4.4], [0.75, 0.03, 1.2], [1.6, 0.14, 2.8], [1.7, 0.16, 3.0]];
pub fn crown(k: usize, h: f32) -> f32 { let c = CROWN[k.min(6)]; (c[0] + c[1] * h).min(c[2]) }
/// The models of each kind: pine, oak, broadleaf, cypress, olive, arbutus.
pub const MODELS: [&[&str]; 7] = [&[], &["aleppo_pine/0", "aleppo_pine/1", "aleppo_pine/2"], &["wood_oak/0"], &["nettle_tree/0"], &["cypress/0"], &["olive_tree/0"], &["arbutus/0"]];

impl Woods {
    pub fn load(path: &str) -> Result<Woods, String> {
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?).map_err(|e| format!("{path}: {e}"))?;
        let f = |k: &str| j[k].as_f64().unwrap_or(0.0); let mut q = Vec::new();
        flate2::read::ZlibDecoder::new(&crate::pack::b64(j["data"].as_str().unwrap_or(""))[..]).read_to_end(&mut q).map_err(|e| format!("{path}: {e}"))?;
        let (nx, nz) = (f("nx") as i32, f("nz") as i32); let n = (nx * nz) as usize; if q.len() != n * 4 { return Err(format!("{path}: not the file this game knows")); }
        Ok(Woods { x0: f("x0") as f32, z0: f("z0") as f32, step: f("step") as f32, nx, nz, a: (0..n).map(|i| [q[i], q[n + i], q[2 * n + i], q[3 * n + i]]).collect() })
    }
    fn at(&self, i: i32, j: i32) -> [u8; 4] { if i < 0 || j < 0 || i >= self.nx || j >= self.nz { [0; 4] } else { self.a[(j * self.nx + i) as usize] } }
    /// Leaves only a share of the trees on a spot, as pines.
    pub fn thin(&mut self, x: f32, z: f32, keep: f32) { let (i, j) = self.square(x, z); if i < 0 || j < 0 || i >= self.nx || j >= self.nz { return; } let a = &mut self.a[(j * self.nx + i) as usize]; if hash(i, j + 77) >= keep { a[0] = 0; } else if a[1] & 7 > 1 { a[1] = a[1] & !7 | 1; } }
    fn square(&self, x: f32, z: f32) -> (i32, i32) { (((x - self.x0) / self.step).floor() as i32, ((z - self.z0) / self.step).floor() as i32) }
    /// What lies under the trees at x, z: 0 not our woods, 1 litter, 2 scrub, 3 meadow, 4 lawn, 5 bare; and how thick the scrub is, 0 to 1.
    pub fn floor(&self, x: f32, z: f32) -> (u8, f32) { if self.a.is_empty() { return (0, 0.0); } let (i, j) = self.square(x, z); let a = self.at(i, j); (a[2], (a[3] >> 4) as f32 / 15.0) }
    pub fn tree(&self, i: i32, j: i32) -> Option<Tree> {
        let a = self.at(i, j); if a[0] == 0 || a[1] & 7 == 0 { return None; } let s = self.step;
        Some(Tree { x: self.x0 + i as f32 * s + ((a[1] >> 3 & 3) as f32 + 0.5) * s / 4.0, z: self.z0 + j as f32 * s + ((a[1] >> 5 & 3) as f32 + 0.5) * s / 4.0, h: a[0] as f32 / 8.0, kind: ((a[1] & 7) as usize).min(6), c: hash(i, j) })
    }
    pub fn near(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(Tree)) { if self.a.is_empty() { return; } let ((i0, j0), (i1, j1)) = (self.square(x - r, z - r), self.square(x + r, z + r)); for j in j0..=j1 { for i in i0..=i1 { if let Some(t) = self.tree(i, j) { if (t.x - x).hypot(t.z - z) < r { f(t); } } } } }
    /// How much of the land round x, z is under trees, and how high they stand.
    pub fn thick(&self, x: f32, z: f32, r: i32) -> (f32, f32) { if self.a.is_empty() { return (0.0, 0.0); } let (i, j) = self.square(x, z); let (mut n, mut h) = (0, 0.0); for b in -r..=r { for a in -r..=r { let q = self.at(i + a, j + b); if q[0] > 0 { n += 1; h += q[0] as f32 / 8.0; } } } (n as f32 / ((2 * r + 1) * (2 * r + 1)) as f32, h / n.max(1) as f32) }
    pub fn shade(kind: usize, c: f32) -> [f32; 3] { let a = [[0.075, 0.085, 0.035], [0.100, 0.115, 0.052], [0.050, 0.070, 0.026], [0.078, 0.115, 0.034], [0.030, 0.048, 0.022], [0.155, 0.170, 0.115], [0.072, 0.095, 0.032]][kind]; let k = 0.72 + 0.56 * c; a.map(|v| v * k) }
    /// The skin over the crowns of one cell: a peak for each tree, a dip between them.
    pub fn skin(&self, key: Key, land: &Land) -> (Vec<V>, Vec<u32>) {
        let (ox, oz) = (key.0 as f32 * CELL, key.1 as f32 * CELL); if self.a.is_empty() { return Default::default(); }
        let ((i0, j0), n) = (self.square(ox + 0.01, oz + 0.01), (CELL / self.step).ceil() as i32 + 1); let w = n + 1;
        // tops, one a square: where nothing grows the skin lies under the ground
        let top = |i: i32, j: i32| -> ([f32; 3], Option<[f32; 3]>) { match self.tree(i, j) { Some(t) => ([t.x, t.h * 0.92, t.z], Some(Self::shade(t.kind, t.c))), None => ([self.x0 + (i as f32 + 0.5) * self.step, -2.0, self.z0 + (j as f32 + 0.5) * self.step], None) } };
        let tops: Vec<_> = (0..w * w).map(|k| top(i0 + k % w, j0 + k / w)).collect(); if tops.iter().filter(|t| t.1.is_some()).count() < 6 { return Default::default(); }
        let (mut v, mut ix) = (Vec::new(), Vec::new()); let put = |v: &mut Vec<V>, p: [f32; 3], c: [f32; 3], a: f32, n: [f32; 3]| { v.push(V { pos: [p[0] - ox, land.height(p[0], p[2]) + p[1], p[2] - oz], nm: nm(n, CANOPY), col: rgba(c, a), uv: 0 }); };
        let at = |i: i32, j: i32| &tops[(j.clamp(0, w - 1) * w + i.clamp(0, w - 1)) as usize];
        for j in 0..w { for i in 0..w { let t = at(i, j); let g = land.normal(t.0[0], t.0[2]); let k = hash(i0 + i, j0 + j + 900); let a = k * 6.283; let own = self.tree(i0 + i, j0 + j).is_some_and(|t| t.kind == 3); put(&mut v, t.0, t.1.unwrap_or([0.05, 0.055, 0.025]), if own { 0.5 } else { 1.0 }, [g[0] + a.cos() * 0.25, g[1], g[2] + a.sin() * 0.25]); } }
        for j in 0..n { for i in 0..n {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]; let full = q.iter().filter(|t| t.1.is_some()).count(); if full == 0 { continue; }
            let mid = |k: usize| q.iter().map(|t| t.0[k]).sum::<f32>() / 4.0; let h = q.iter().map(|t| t.0[1]).fold(f32::MAX, f32::min).max(-2.0); let c = q.iter().find_map(|t| t.1).unwrap().map(|v| v * 0.5);
            let (x, z) = (mid(0), mid(2)); let o = v.len() as u32; put(&mut v, [x, if full == 4 { h * 0.84 } else { h.max(0.0) * 0.4 - 0.8 }, z], c, 1.0, land.normal(x, z));
            let e = [j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i].map(|k| k as u32); for k in 0..4 { ix.extend([o, e[(k + 1) % 4], e[k]]); }
        } }
        (v, ix)
    }
}

/// The models that stand for the trees and for what grows under them.
#[derive(Default)]
pub struct Wild { pub trees: Vec<Vec<u16>>, pub scrub: Vec<u16>, pub low: Vec<u16>, pub grass: Vec<u16>, pub rare: Vec<u16>, pub stones: Vec<u16> }
impl Wild {
    pub fn new(n: &crate::cell::Names) -> Wild { let f = |l: &[&str]| -> Vec<u16> { l.iter().filter_map(|k| n.of(k)).collect() }; Wild { trees: MODELS.iter().map(|l| f(l)).collect(), scrub: f(&["scrub/0", "scrub/1", "scrub/2", "arbutus/0", "broom/0", "rosemary/0", "cistus/0"]), low: f(&["garrigue/0", "garrigue/1", "garrigue/2", "garrigue/3", "cistus/1", "rosemary/0", "cistus/0", "lavender/0"]), grass: f(&["wild_grass/0", "wild_grass/1", "wild_grass/2", "wild_grass/3", "wildflowers/2", "wildflowers/0", "wildflowers/1"]), rare: f(&["agave/0", "prickly_pear/0", "small_palm/0", "agave/0"]), stones: f(&["hill_stones/0", "hill_stones/1", "hill_stones/2"]) } }
    /// Which shape a tree takes: the young ones have their own.
    pub fn shape(&self, t: &Tree) -> Option<u16> { let l = self.trees.get(t.kind)?; if l.is_empty() { return None; } Some(l[if t.h < 6.2 { 2 } else { (t.c * 7.31 % 1.0 * 2.0) as usize } % l.len()]) }
    /// What grows low on the ground round x, z: model, place, size.
    pub fn under(&self, w: &Woods, st: &crate::world::Streets, x: f32, z: f32, r: f32, mut f: impl FnMut(u16, f32, f32, f32, f32)) {
        if w.floor(x, z).0 == 0 && [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().all(|q| w.floor(x + q.0, z + q.1).0 == 0) { return; }
        const S: f32 = 1.7; for j in ((z - r) / S).floor() as i32..=((z + r) / S) as i32 { for i in ((x - r) / S).floor() as i32..=((x + r) / S) as i32 {
            let (a, b, e) = (hash(i, j + 50000), hash(j, i + 30000), hash(i + 70000, j)); let (px, pz) = ((i as f32 + a) * S, (j as f32 + b) * S); if (px - x).hypot(pz - z) > r { continue; } let (g, t) = w.floor(px, pz); if g == 0 || g == 4 { continue; }
            let l = match g { 1 if e < 0.10 + t * 0.22 => &self.scrub, 1 if e > 0.90 => &self.grass, 2 if e < 0.16 + t * 0.2 => &self.scrub, 2 if e < 0.52 => &self.low, 2 if e < 0.75 => &self.grass, 3 if e < 0.42 => &self.grass, 3 if e < 0.47 => &self.low, 5 | 6 if e < 0.22 => &self.grass, 5 | 6 if e < 0.34 => &self.low, 5 | 6 if e < 0.42 => &self.stones, 2 | 5 | 6 if e > 0.988 => &self.rare, _ => continue };
            if l.is_empty() || [(0.0, 0.0), (0.9, 0.0), (-0.9, 0.0), (0.0, 0.9), (0.0, -0.9)].iter().any(|q| st.surface(px + q.0, pz + q.1) != 2) { continue; }
            f(l[(hash(i * 3, j * 7) * l.len() as f32) as usize % l.len()], px, pz, 0.7 + 0.6 * hash(j * 5, i), e * 57.0 % 6.283);
        } }
    }
}
