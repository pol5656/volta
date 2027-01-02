// What the game knows of the shape of a tree: the same tree for far away, made of a few of its own sprays; where on its boughs a bird can sit; and where there is wood to fly into. All of it is read from the models when the game starts. A part of the game (game.rs) of its own.
use super::*;
use crate::models::{Library, V};
use crate::world::hash;

const WOOD: u32 = 11; const LEAF: u32 = 10;
/// The size of a grain of wood, in metres of the model.
const GRAIN: f32 = 0.14;
pub struct Shape { /** on top of a bough: where a bird finds hold */ pub holds: Vec<[f32; 3]>, /** the grains that are wood */ wood: HashSet<[i16; 3]>, r: f32 }
#[derive(Default)] pub struct Boughs { of: HashMap<u16, Shape> }

fn grain(p: Vec3) -> [i16; 3] { (p / GRAIN).floor().to_array().map(|v| v as i16) }
/// From the city to the tree's own measure, and back: as `turn` in shader.wgsl.
fn into(i: &Inst, p: Vec3) -> Vec3 { let d = p - Vec3::from(i.pos); let (s, c) = i.yaw.sin_cos(); Vec3::new((d.x * c + d.z * s) / i.sx, d.y / i.sy, (d.z * c - d.x * s) / i.sx) }
fn out_of(i: &Inst, q: [f32; 3]) -> Vec3 { let (x, y, z) = (q[0] * i.sx, q[1] * i.sy, q[2] * i.sx); let (s, c) = i.yaw.sin_cos(); Vec3::from(i.pos) + Vec3::new(x * c - z * s, y, x * s + z * c) }

/// A tree of `cards` sprays and little wood. The sprays grow as much as they get fewer, so that the crown keeps its shape, its holes and its colour; a ball would show its corners against the sky.
pub fn afar(lib: &Library, m: usize, cards: usize, twigs: usize) -> (Vec<V>, Vec<u32>) {
    let r = lib.mesh[m]; let at = |k: u32| lib.v[(r.vo + k) as usize]; let ix = &lib.i[r.io as usize..(r.io + r.n) as usize]; let pos = |k: u32| Vec3::from(at(k).pos); let (mut v, mut i) = (Vec::new(), Vec::new());
    let (mut leaf, mut wood, mut rest) = (Vec::new(), Vec::new(), Vec::new()); let mut k = 0; while k + 2 < ix.len() { let t = [ix[k], ix[k + 1], ix[k + 2]]; match at(t[0]).nm >> 24 { LEAF if k + 5 < ix.len() && at(ix[k + 3]).nm >> 24 == LEAF => { leaf.push([t[0], t[1], t[2], ix[k + 5]]); k += 6; continue; } WOOD => wood.push(((pos(t[1]) - pos(t[0])).cross(pos(t[2]) - pos(t[0])).length(), t)), _ => rest.push(t) } k += 3; }
    let some = (cards as f32 / leaf.len().max(1) as f32).min(1.0); let grow = some.powf(-0.5).min(4.5) * if some < 1.0 { 0.84 } else { 1.0 }; let mut owed = 0.5;
    for q in &leaf { owed += some; if owed < 1.0 { continue; } owed -= 1.0; let c = q.iter().map(|k| pos(*k)).sum::<Vec3>() / 4.0; let o = v.len() as u32; let edge = Vec3::new(r.r * 0.9, r.h, r.r * 0.9); for k in q { let mut a = at(*k); let p = c + (pos(*k) - c) * grow; a.pos = p.clamp(Vec3::new(-edge.x, 0.3, -edge.z), edge).to_array(); v.push(a); } i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); }
    wood.sort_by(|a, b| b.0.total_cmp(&a.0)); for t in wood.iter().take(twigs).map(|w| &w.1).chain(&rest) { for k in t { i.push(v.len() as u32); v.push(at(*k)); } } (v, i)
}

impl Boughs {
    pub fn read(&mut self, lib: &Library, name: u16, m: [usize; 2]) {
        let mut holds: Vec<[f32; 3]> = Vec::new(); let mut wood = HashSet::new(); let whole = lib.mesh[m[0]];
        for (n, m) in m.iter().enumerate() { let r = lib.mesh[*m]; let ix = &lib.i[r.io as usize..(r.io + r.n) as usize]; let at = |k: u32| &lib.v[(r.vo + k) as usize]; for t in ix.chunks_exact(3).filter(|t| at(t[0]).nm >> 24 == WOOD) { let p = [0, 1, 2].map(|k| Vec3::from(at(t[k]).pos));
            if n == 0 { for k in 0..3 { let a = at(t[k]); let up = (a.nm >> 8 & 255) as u8 as i8 as f32 / 127.0; if up > 0.72 && p[k].y > (whole.h * 0.30).max(1.8) && p[k].x.hypot(p[k].z) > 0.3 { holds.push(a.pos); } } }
            if n == 1 { for k in 0..3 { let (a, b) = (p[k], p[(k + 1) % 3]); let s = (a.distance(b) / GRAIN * 1.2).ceil().max(1.0); for j in 0..=s as i32 { wood.insert(grain(a.lerp(b, j as f32 / s))); } } } } }
        let mut had = HashSet::new(); holds.retain(|p| had.insert(grain(Vec3::from(*p) * 0.7))); self.of.insert(name, Shape { holds, wood, r: whole.r });
    }
    pub fn holds(&self, m: u16) -> &[[f32; 3]] { self.of.get(&m).map_or(&[], |s| &s.holds) }
}

/// A tree of the woods as it is drawn.
pub fn wild_tree(wild: &Wild, lods: &[Lod], land: &Land, t: &crate::wood::Tree) -> Option<(u16, Inst)> { let k = wild.shape(t)?; let o = &lods[k as usize]; let c = crate::wood::crown(t.kind, t.h); Some((k, Inst { pos: [t.x, land.height(t.x, t.z) - 0.05, t.z], yaw: t.c * 57.0 % 6.283, sx: c / (o.r * 0.62).max(0.5), sy: t.h / o.h.max(0.5), tint: 0, phase: t.c })) }

impl Game {
    /// The trees with their foot near a place, those of the streets and those of the woods.
    pub fn trees_about(&self, x: f32, z: f32, r: f32) -> Vec<(u16, Inst)> {
        let mut out = Vec::new(); for i in cell_of(x - r)..=cell_of(x + r) { for j in cell_of(z - r)..=cell_of(z + r) { if let Some(l) = self.cells.get(&(i, j)) { out.extend(l.puts.iter().filter(|q| (q.inst.pos[0] - x).abs() < r && (q.inst.pos[2] - z).abs() < r && self.boughs.of.contains_key(&q.model)).map(|q| (q.model, q.inst))); } } }
        if !self.streets.low.under() { self.woods.near(x, z, r, |t| if let Some((k, i)) = wild_tree(&self.wild, &self.lods, &self.land, &t) { out.push((k, i)); }); } out
    }
    /// One of the boughs of the tree nearest to x, z.
    pub fn bough_near(&self, x: f32, z: f32, pick: f32) -> Option<Vec3> {
        let l = self.trees_about(x, z, 14.0); let far = |q: &Inst| (q.pos[0] - x).hypot(q.pos[2] - z); let (m, i) = l.iter().filter(|q| self.lods[q.0 as usize].h * q.1.sy > 3.5 && !self.boughs.holds(q.0).is_empty()).min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)))?; let h = self.boughs.holds(*m); Some(out_of(i, h[(pick * h.len() as f32) as usize % h.len()]))
    }
    /// Another hold for somebody who came along: on the same bough or the next one.
    pub fn beside(&self, p: Vec3, pick: f32) -> Option<Vec3> { let mut l: Vec<Vec3> = Vec::new(); for (m, i) in self.trees_about(p.x, p.z, 12.0) { l.extend(self.boughs.holds(m).iter().map(|h| out_of(&i, *h)).filter(|q| (0.22..1.7).contains(&q.distance(p)))); } (!l.is_empty()).then(|| l[(pick * l.len() as f32) as usize % l.len()]) }
    /// The hold nearest to a bird in the air, if there is one within reach.
    pub fn hold_at(&self, p: Vec3, reach: f32) -> Option<Vec3> { self.trees_about(p.x, p.z, 12.0).iter().flat_map(|(m, i)| self.boughs.holds(*m).iter().map(|h| out_of(i, *h))).filter(|q| q.distance(p) < reach).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))) }
    /// Whether there is a trunk or a bough at a place.
    pub fn wood_at(&self, near: &[(u16, Inst)], p: Vec3) -> bool { near.iter().any(|(m, i)| { let Some(s) = self.boughs.of.get(m) else { return false }; let q = into(i, p); q.y > 0.0 && q.x.hypot(q.z) < s.r && s.wood.contains(&grain(q)) }) }
}

/// Trees do not all change their shape at the same distance: a line of them would be seen to do it.
pub fn own_way(i: &Inst) -> f32 { 0.86 + 0.28 * hash((i.pos[0] * 8.0) as i32, (i.pos[2] * 8.0) as i32) }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn a_place_in_a_tree_and_back() { let i = Inst { pos: [5.0, 2.0, -3.0], yaw: 1.1, sx: 1.3, sy: 0.8, tint: 0, phase: 0.0 }; let q = [1.5, 4.0, -0.7]; assert!(into(&i, out_of(&i, q)).distance(Vec3::from(q)) < 1e-4); }
}
