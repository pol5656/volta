// Shapes that bake/bake.mjs took from the browser game's own model code.
use std::collections::HashMap;
use bytemuck::{Pod, Zeroable};

/// A corner of anything but a wall. `nm`: normal in three signed bytes, material in the fourth. `col`: square root of linear light.
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable, Debug)]
pub struct V { pub pos: [f32; 3], pub nm: u32, pub col: u32, pub uv: u32 }
/// One copy of a shape. `tint` colours the painted parts, `phase` tells copies apart.
#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable, Debug)]
pub struct Inst { pub pos: [f32; 3], pub yaw: f32, pub sx: f32, pub sy: f32, pub tint: u32, pub phase: f32 }

pub fn nm(n: [f32; 3], mat: u32) -> u32 { let b = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8 as u32; b(n[0]) | b(n[1]) << 8 | b(n[2]) << 16 | mat << 24 }
pub fn rgba(c: [f32; 3], a: f32) -> u32 { let b = |v: f32| (v.clamp(0.0, 1.0).sqrt() * 255.0).round() as u32; b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | ((a.clamp(0.0, 1.0) * 255.0) as u32) << 24 }
/// A colour as written on the screen, 0xrrggbb, in linear light.
pub fn hex(h: u32) -> [f32; 3] { [16, 8, 0].map(|s| { let v = (h >> s & 255) as f32 / 255.0; if v < 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }) }

#[derive(Clone, Copy, Debug, Default)]
pub struct Range { pub vo: u32, pub io: u32, pub n: u32, pub r: f32, pub h: f32 }

#[derive(Default)]
pub struct Library { pub v: Vec<V>, pub i: Vec<u32>, pub mesh: Vec<Range>, by: HashMap<String, usize>, pub heads: Vec<serde_json::Value>, /** the people among them, who change with the weather */ pub people: Vec<crate::dress::Fitting> }
impl Library {
    pub fn read(&mut self, path: &str, prefix: &str) -> Result<(), String> {
        let b = std::fs::read(path).map_err(|e| format!("{path}: {e}. Run: node volta-rs/bake/bake.mjs"))?;
        let hl = u32::from_le_bytes(b[0..4].try_into().unwrap()) as usize;
        let head: serde_json::Value = serde_json::from_slice(&b[4..4 + hl]).map_err(|e| format!("{path}: {e}"))?;
        let (nv, ni) = (head["vertices"].as_u64().unwrap_or(0) as usize, head["indices"].as_u64().unwrap_or(0) as usize);
        let (v0, i0, at) = (self.v.len() as u32, self.i.len() as u32, 4 + hl);
        self.v.extend(bytemuck::pod_collect_to_vec::<u8, V>(&b[at..at + nv * 24]));
        self.i.extend(bytemuck::pod_collect_to_vec::<u8, u32>(&b[at + nv * 24..at + nv * 24 + ni * 4]));
        for m in head["meshes"].as_array().into_iter().flatten() {
            let g = |k: &str| m[k].as_f64().unwrap_or(0.0);
            self.push(&format!("{prefix}{}", m["name"].as_str().unwrap_or("")), Range { vo: v0 + g("vo") as u32, io: i0 + g("io") as u32, n: g("in") as u32, r: g("r") as f32, h: g("h") as f32 });
        }
        self.heads.push(head);
        Ok(())
    }
    pub fn of(v: Vec<V>, i: Vec<u32>) -> Library { Library { v, i, ..Default::default() } }
    pub fn push(&mut self, name: &str, r: Range) { self.by.insert(name.into(), self.mesh.len()); self.mesh.push(r); }
    pub fn add(&mut self, name: &str, v: &[V], i: &[u32]) {
        let r = Range { vo: self.v.len() as u32, io: self.i.len() as u32, n: i.len() as u32, r: v.iter().map(|q| q.pos[0].hypot(q.pos[2])).fold(0.0, f32::max), h: v.iter().map(|q| q.pos[1]).fold(0.0, f32::max) };
        self.v.extend_from_slice(v); self.i.extend_from_slice(i); self.push(name, r);
    }
    pub fn names(&self) -> impl Iterator<Item = &String> { self.by.keys() }
    pub fn find(&self, name: &str) -> Option<usize> { self.by.get(name).copied() }
    /// The near and the far version of a model; the near one stands in for a far one that is missing.
    pub fn pair(&self, name: &str) -> Option<[usize; 2]> { let a = self.find(&format!("{name}/0"))?; Some([a, self.find(&format!("{name}/1")).unwrap_or(a)]) }
}

/// A round crown on a stick, for trees too far away to count leaves.
pub fn blob_tree() -> (Vec<V>, Vec<u32>) {
    let (mut v, mut ix) = (Vec::new(), Vec::new());
    let (rings, seg) = (6, 9);
    for r in 0..=rings {
        let a = r as f32 / rings as f32 * std::f32::consts::PI;
        for s in 0..seg {
            let b = (s as f32 + r as f32 * 0.5) / seg as f32 * std::f32::consts::TAU;
            let n = [a.sin() * b.cos(), a.cos(), a.sin() * b.sin()];
            let k = 0.86 + 0.28 * crate::world::hash(r * 31 + s, 5);
            let shade = 0.5 + 0.5 * (n[1] * 0.5 + 0.5);
            v.push(V { pos: [n[0] * 0.36 * k, 0.64 + n[1] * 0.36 * k, n[2] * 0.36 * k], nm: nm(n, 12), col: rgba([0.105 * shade, 0.165 * shade, 0.04 * shade], shade), uv: 0 });
        }
    }
    for r in 0..rings { for s in 0..seg { let (a, b) = (r * seg + s, r * seg + (s + 1) % seg); ix.extend([a, a + seg, b, b, a + seg, b + seg].map(|q| q as u32)); } }
    let o = v.len() as u32;
    for s in 0..4 { let a = s as f32 * std::f32::consts::FRAC_PI_2; for y in [0.0, 0.4] { v.push(V { pos: [a.cos() * 0.014, y, a.sin() * 0.014], nm: nm([a.cos(), 0.0, a.sin()], 11), col: rgba([0.12, 0.09, 0.06], 0.7), uv: 0 }); } }
    for s in 0..4u32 { let (a, b) = (o + s * 2, o + (s + 1) % 4 * 2); ix.extend([a, b, a + 1, a + 1, b, b + 1]); }
    (v, ix)
}
