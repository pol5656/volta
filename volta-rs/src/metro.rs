// The ways down to the metro: at each the ground is cut open, steps go down between tiled walls, and the lit hall of the station shows at their foot. Lifts, and red signs where there is no more to see.
use crate::models::{nm, rgba, V};
use crate::world::KERB;
use glam::Vec3;

/// Half the width of the steps; where they begin and where the opening ends; going and rise of a step, and how many there are.
pub const HALF: f32 = 0.96; pub const TOP: f32 = -1.66; pub const END: f32 = 3.14; const GO: f32 = 0.30; const RISE: f32 = 0.165; const N: usize = 22;
pub const DEEP: f32 = RISE * N as f32; pub const FOOT: f32 = TOP + GO * N as f32; const BACK: f32 = 12.4; const WIDE: f32 = 2.7;
/// Where the slab before the first step begins.
const SILL: f32 = -2.42;
/// How high the walls of the passage go once it is under the pavement, which may fall away there.
const UNDER: f32 = -0.28;
/// In the shader: 31 is lit by the lamps down there, and tiled where a is less than .7
const LIT: u32 = 31;

/// An entrance: the middle of its parapet, which way one looks coming out, 0 stairs 1 escalator 2 lift 3 only a sign, and how the street rises that way.
#[derive(Clone, Copy, Debug, Default)] pub struct Well { pub x: f32, pub z: f32, pub yaw: f32, pub kind: u8, pub rise: f32 }
impl Well {
    pub fn open(&self) -> bool { self.kind < 2 }
    pub fn at(&self, x: f32, z: f32) -> [f32; 2] { let (s, c) = self.yaw.sin_cos(); [self.x + x * c - z * s, self.z + x * s + z * c] }
    pub fn local(&self, x: f32, z: f32) -> [f32; 2] { let (s, c) = self.yaw.sin_cos(); let (dx, dz) = (x - self.x, z - self.z); [dx * c + dz * s, -dx * s + dz * c] }
    pub fn hole(&self) -> [[f32; 2]; 4] { [self.at(-HALF - 0.06, SILL + 0.03), self.at(HALF + 0.06, SILL + 0.03), self.at(HALF + 0.06, END + 0.05), self.at(-HALF - 0.06, END + 0.05)] }
    /// How far below the street the steps are here, and the first metres of the passage at their foot.
    pub fn down(&self, x: f32, z: f32) -> Option<f32> { if !self.open() { return None; } let [a, b] = self.local(x, z); (a.abs() < HALF + 0.02 && b > TOP && b < FOOT + 3.0).then(|| { let q = (b - TOP) / GO; let i = q.floor(); ((i + ((q - i) * 2.5).min(1.0)) * RISE).min(DEEP) }) }
    /// For whoever only passes by, the whole entrance stands in the way: the nearest place beside it, and which way leads off it.
    pub fn off(&self, x: f32, z: f32, r: f32) -> Option<([f32; 2], [f32; 2])> { if !self.open() { return None; } let [a, b] = self.local(x, z); let (w, lo, hi) = (HALF + 0.12 + r, TOP - 0.05 - r, END + 0.1 + r); if a.abs() >= w || b <= lo || b >= hi { return None; } let l = [(w - a.abs(), [w.copysign(a), b], [1f32.copysign(a), 0.0]), (b - lo, [a, lo], [0.0, -1.0]), (hi - b, [a, hi], [0.0, 1.0])]; let q = l.iter().min_by(|p, q| p.0.total_cmp(&q.0)).unwrap(); let (o, e) = (self.at(0.0, 0.0), self.at(q.2[0], q.2[1])); Some((self.at(q.1[0], q.1[1]), [e[0] - o[0], e[1] - o[1]])) }
    /// The nearer rail beside somebody on the steps, at the height of a hand: where it is, and how far from the ground there it is.
    pub fn rail(&self, x: f32, z: f32) -> Option<([f32; 2], f32)> { let [a, b] = self.local(x, z); (self.down(x, z).is_some() && b > TOP + 0.35 && b < FOOT - 0.3).then(|| { let s = if a < 0.0 { -1.0 } else { 1.0 }; (self.at(s * 0.85, b), 0.9 - (b - TOP) / GO * RISE + crate::world::KERB) }) }
    /// Whether something of radius r would stand on the entrance or right before it.
    pub fn takes(&self, x: f32, z: f32, r: f32) -> bool { let [a, b] = self.local(x, z); match self.kind { 0 | 1 => a.abs() < 1.45 + r && b > -3.0 - r && b < 3.5 + r, 2 => a.abs() < 1.2 + r && b > -2.0 - r && b < 1.2 + r, _ => a.hypot(b) < 0.5 + r } }
    /// The parapet, or the cabin of the lift.
    pub fn walls(&self) -> Vec<[f32; 4]> { let l: &[[f32; 4]] = match self.kind { 0 | 1 => &[[-1.06, -1.8, -1.06, 3.2], [1.06, -2.3, 1.06, 3.2], [-1.06, 3.2, 1.06, 3.2]], 2 => &[[-0.95, -0.95, -0.66, -0.95], [0.66, -0.95, 0.95, -0.95], [0.95, -0.95, 0.95, 0.95], [0.95, 0.95, -0.95, 0.95], [-0.95, 0.95, -0.95, -0.95]], _ => &[] }; l.iter().map(|w| { let (a, b) = (self.at(w[0], w[1]), self.at(w[2], w[3])); [a[0], a[1], b[0], b[1]] }).collect() }
    pub fn over(&self, land: &crate::world::Land) -> f32 { land.height(self.x, self.z) + KERB }
}

pub struct Mesh { pub v: Vec<V>, pub i: Vec<u32> }
impl Mesh {
    pub fn quad(&mut self, q: [Vec3; 4], n: Vec3, mat: u32, c: [f32; 3], a: f32) { let o = self.v.len() as u32; for p in q { self.v.push(V { pos: p.to_array(), nm: nm(n.to_array(), mat), col: rgba(c, a), uv: 0 }); } self.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]); }
    /// A box from corner to corner. a: see LIT
    pub fn block(&mut self, lo: [f32; 3], hi: [f32; 3], mat: u32, c: [f32; 3], a: f32) {
        let (lo, hi) = (Vec3::from(lo), Vec3::from(hi)); for k in 0..3 { for (d, s) in [(lo[k], -1.0), (hi[k], 1.0)] { let (b, e) = ((k + 1) % 3, (k + 2) % 3); let p = |x: f32, y: f32| { let mut q = Vec3::ZERO; q[k] = d; q[b] = x; q[e] = y; q }; let mut n = Vec3::ZERO; n[k] = s; self.quad([p(lo[b], lo[e]), p(hi[b], lo[e]), p(hi[b], hi[e]), p(lo[b], hi[e])], n, mat, c, a); } }
    }
    /// A round bar.
    pub fn bar(&mut self, a: Vec3, b: Vec3, r: f32, mat: u32, c: [f32; 3]) { let d = (b - a).normalize(); let x = d.any_orthonormal_vector(); let y = d.cross(x); let at = |k: usize| { let g = k as f32 / 6.0 * 6.2832; x * g.cos() + y * g.sin() }; for k in 0..6 { let (m, n) = (at(k), at(k + 1)); self.quad([a + m * r, a + n * r, b + n * r, b + m * r], (m + n).normalize(), mat, c, 1.0); } }
    /// The red diamond with its M, looking to the side s of x.
    fn sign(&mut self, at: Vec3, n: Vec3, r: f32, back: Option<[f32; 3]>) {
        let side = Vec3::new(-n.z, 0.0, n.x); let p = |u: f32, v: f32, d: f32| at + side * u * r + Vec3::Y * v * r + n * d; let (white, red) = ([0.85, 0.84, 0.82], [0.60, 0.008, 0.012]); let (edge, ink) = match back { Some(_) => (white, red), None => (red, white) };
        self.quad([p(0.0, -1.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(-1.0, 0.0, 0.0)], n, 24, edge, 1.0);
        for (a, b) in [((-0.32, -0.3), (-0.32, 0.32)), ((0.32, -0.3), (0.32, 0.32)), ((-0.32, 0.32), (0.0, -0.08)), ((0.0, -0.08), (0.32, 0.32))] { let d = glam::Vec2::new(b.0 - a.0, b.1 - a.1).normalize() * 0.075; self.quad([p(a.0 - d.y, a.1 + d.x, 0.004), p(a.0 + d.y, a.1 - d.x, 0.004), p(b.0 + d.y, b.1 - d.x, 0.004), p(b.0 - d.y, b.1 + d.x, 0.004)], n, 24, ink, 1.0); }
    }
}
const TILE: [f32; 3] = [0.66, 0.65, 0.61]; const STONE: [f32; 3] = [0.20, 0.198, 0.19]; const STEEL: [f32; 3] = [0.42, 0.44, 0.45]; const RED: [f32; 3] = [0.42, 0.02, 0.03]; const DARK: [f32; 3] = [0.05, 0.052, 0.056]; const YELLOW: [f32; 3] = [0.60, 0.44, 0.03];

/// Everything below the street, measured from the middle of the parapet; the steps go down towards +z. escalator: one runs beside the steps.
pub fn well(escalator: bool) -> (Vec<V>, Vec<u32>) {
    let mut m = Mesh { v: Vec::new(), i: Vec::new() }; let t = 0.5; // tiled
    for s in [-1.0f32, 1.0] { let x = |a: f32, b: f32| (if s < 0.0 { -b } else { a }, if s < 0.0 { -a } else { b }); let (a, b) = x(HALF, HALF + 0.09); let end = END + 0.1; m.block([a, -DEEP - 0.05, TOP], [b, -0.002, end], LIT, TILE, t); m.block([a, -DEEP - 0.05, end], [b, UNDER, FOOT + 0.03], LIT, TILE, t);
        // a red band that follows the steps, a dark foot under it, and the rail
        let xi = s * (HALF - 0.004); let y = |z: f32| -(z - TOP) / GO * RISE; let (z0, z1) = (TOP + 0.05, FOOT); let n = Vec3::new(-s, 0.0, 0.0); for (lo, hi, c) in [(1.42, 1.56, RED), (-0.2, 0.16, DARK)] { let mut q = vec![(z0, 0.0f32)]; if lo > 0.0 { q[0].0 = TOP + (lo + 0.02) / RISE * GO; } let z0 = q[0].0; let top = |z: f32| (y(z) + hi).min(0.0); m.quad([Vec3::new(xi, y(z0) + lo, z0), Vec3::new(xi, y(z1) + lo, z1), Vec3::new(xi, top(z1), z1), Vec3::new(xi, top(z0), z0)], n, LIT, c, 1.0); }
        m.bar(Vec3::new(s * 0.85, y(-0.06) + 0.9, -0.06), Vec3::new(s * 0.85, y(FOOT) + 0.9, FOOT), 0.024, LIT, STEEL); m.bar(Vec3::new(s * 0.85, 0.9 - DEEP, FOOT), Vec3::new(s * 0.85, 0.9 - DEEP, FOOT + 0.5), 0.024, LIT, STEEL);
        }
    for k in 0..N { let z = TOP + GO * k as f32; let y = -RISE * (k + 1) as f32; let w = HALF + 0.03; m.block([-w, y - 0.3, z - 0.01], [w, y, z + GO + if k + 1 == N { -0.003 } else { 0.02 }], LIT, STONE, 1.0); let w = HALF + 0.02; m.block([-w, y - 0.012, z + GO - 0.035], [w, y + if k + 1 == N { 0.008 } else { 0.004 }, z + GO + if k + 1 == N { -0.001 } else { 0.025 }], LIT, if k == 0 || k + 1 == N { YELLOW } else { [0.34, 0.33, 0.31] }, 1.0); }
    if escalator { let y = |z: f32| -(z - TOP) / GO * RISE; for x in [0.02, HALF - 0.064] { let (z0, z1) = (TOP + 0.35, FOOT); let (a, b) = (x, x + 0.06); let p = |x: f32, z: f32, h: f32| Vec3::new(x, y(z) + h, z); for (h0, h1, mat, c) in [(-0.2f32, 0.72f32, LIT, [0.30, 0.32, 0.33]), (0.72, 0.80, LIT, [0.025; 3])] { m.quad([p(a, z0, h0), p(a, z1, h0), p(a, z1, h1), p(a, z0, h1)], Vec3::NEG_X, mat, c, 1.0); m.quad([p(b, z0, h0), p(b, z1, h0), p(b, z1, h1), p(b, z0, h1)], Vec3::X, mat, c, 1.0); m.quad([p(a, z0, h1), p(b, z0, h1), p(b, z1, h1), p(a, z1, h1)], Vec3::Y, mat, c, 1.0); m.quad([p(a, z0, h0), p(b, z0, h0), p(b, z0, h1), p(a, z0, h1)], Vec3::NEG_Z, mat, c, 1.0); } } }
    // over the lower steps, and the beam one walks under
    m.block([-HALF - 0.05, -0.30, END + 0.05], [HALF + 0.05, UNDER + 0.01, FOOT - 0.01], LIT, [0.55, 0.55, 0.53], 1.0); m.block([-HALF - 0.015, -0.36, END], [HALF + 0.015, -0.008, END + 0.12], LIT, DARK, 1.0); m.block([-HALF - 0.02, -0.78, FOOT - 0.02], [HALF + 0.02, -0.29, FOOT + 0.06], LIT, [0.55, 0.55, 0.53], 1.0);
    m.block([-0.55, -0.33, FOOT - 0.36], [0.55, -0.29, FOOT - 0.24], 6, [1.0, 0.94, 0.82], 1.0);
    // the diamond on the tall red sign of the parapet, and a skirt where the street falls away
    for s in [-1.0f32, 1.0] { m.sign(Vec3::new(1.18 + s * 0.086, 2.88, -1.98), Vec3::new(s, 0.0, 0.0), 0.23, Some(RED)); let (a, b) = if s < 0.0 { (-1.15, -HALF - 0.02) } else { (HALF + 0.02, 1.15) }; m.block([a, -0.7, -1.75], [b, -0.004, 3.22], 1, [0.36, 0.33, 0.30], 1.0); } m.block([-1.14, -0.34, END + 0.02], [1.14, -0.006, END + 0.11], 1, [0.36, 0.33, 0.30], 1.0);
    // a slab with ribs before the first step, clear of the pavement round it. No two surfaces here may lie in one plane: they would flicker
    m.block([-1.05, -0.6, SILL], [1.05, 0.026, TOP - 0.004], 1, [0.30, 0.285, 0.255], 1.0); for k in 0..8 { let z = -2.34 + 0.06 * k as f32; m.block([-0.94, 0.01, z - 0.013], [0.94, 0.031, z + 0.013], 1, [0.44, 0.42, 0.37], 1.0); }
    (m.v, m.i)
}
/// The hall at the foot of the steps where nobody knows the way on: as much of it as one sees from the street.
pub fn stub() -> (Vec<V>, Vec<u32>) {
    let mut m = Mesh { v: Vec::new(), i: Vec::new() }; let t = 0.5; m.block([-WIDE, -0.96, FOOT], [WIDE, -0.30, FOOT + 0.12], LIT, [0.55, 0.55, 0.53], 1.0);
    for s in [-1.0f32, 1.0] { let x = |a: f32, b: f32| (if s < 0.0 { -b } else { a }, if s < 0.0 { -a } else { b }); let (a, b) = x(HALF, WIDE); m.block([a, -DEEP, FOOT + 0.01], [b, -0.9, FOOT + 0.1], LIT, TILE, t); let (a, b) = x(WIDE, WIDE + 0.1); m.block([a, -DEEP, FOOT + 0.02], [b, -0.9, BACK], LIT, TILE, t);
        m.block([if s < 0.0 { -WIDE } else { WIDE - 0.012 }, -DEEP + 1.5, FOOT + 0.03], [if s < 0.0 { -WIDE + 0.012 } else { WIDE }, -DEEP + 1.64, BACK], LIT, RED, 1.0);
        // posters behind glass, lit
        for (k, c) in [(0, [0.75, 0.48, 0.12]), (1, [0.10, 0.36, 0.55])] { let z = 6.4 + 2.3 * k as f32; let w = |d: f32| if s < 0.0 { [-WIDE, -WIDE + d] } else { [WIDE - d, WIDE] }; m.block([w(0.05)[0], -DEEP + 0.75, z], [w(0.05)[1], -DEEP + 2.35, z + 1.15], LIT, DARK, 1.0); m.block([w(0.06)[0], -DEEP + 0.82, z + 0.07], [w(0.06)[1], -DEEP + 2.28, z + 1.08], 24, c, 1.0); m.block([w(0.065)[0], -DEEP + 1.0, z + 0.2], [w(0.065)[1], -DEEP + 1.35, z + 0.95], 24, [0.8, 0.78, 0.7], 1.0); } }
    // the hall
    m.block([-WIDE, -DEEP - 0.1, FOOT], [WIDE, -DEEP, BACK], LIT, [0.31, 0.30, 0.28], 0.65); m.block([-WIDE, -0.95, FOOT + 0.04], [WIDE, -0.85, BACK], LIT, [0.60, 0.60, 0.58], 1.0); m.block([-WIDE, -DEEP, BACK], [WIDE, -0.9, BACK + 0.1], LIT, TILE, t);
    for z in [6.0, 8.0, 10.0, 11.8] { let (w, y) = (1.5, -0.95); m.block([-w, y - 0.03, z - 0.06], [w, y, z + 0.06], 6, [1.0, 0.94, 0.82], 1.0); }
    for k in 0..5 { let x = -1.8 + 0.9 * k as f32; m.block([x - 0.09, -DEEP, 8.9], [x + 0.09, -DEEP + 1.0, 10.3], LIT, STEEL, 1.0); m.block([x - 0.07, -DEEP + 1.0, 9.0], [x + 0.07, -DEEP + 1.02, 9.2], 6, if k == 2 { [0.9, 0.05, 0.03] } else { [0.05, 0.8, 0.25] }, 1.0); if k < 4 { m.block([x + 0.09, -DEEP + 0.35, 9.55], [x + 0.81, -DEEP + 1.5, 9.57], LIT, [0.30, 0.42, 0.42], 1.0); } }
    m.block([-WIDE + 0.1, -DEEP + 2.05, 8.8], [WIDE - 0.1, -DEEP + 2.4, 8.86], LIT, DARK, 1.0); for (x, c) in [(-1.7, [0.75, 0.05, 0.04]), (-1.2, [0.45, 0.12, 0.5]), (1.1, [0.05, 0.45, 0.12]), (1.6, [0.9, 0.6, 0.05])] { m.block([x, -DEEP + 2.11, 8.78], [x + 0.36, -DEEP + 2.34, 8.80], 24, c, 1.0); }
    m.block([-0.85, -DEEP, BACK - 0.02], [0.85, -DEEP + 2.0, BACK], LIT, [0.03; 3], 1.0); m.sign(Vec3::new(0.0, -DEEP + 2.3, BACK - 0.03), Vec3::NEG_Z, 0.24, None);
    (m.v, m.i)
}
/// A cabin of steel and glass, with its door towards -z.
pub fn lift() -> (Vec<V>, Vec<u32>) {
    let mut m = Mesh { v: Vec::new(), i: Vec::new() }; m.block([-1.0, -0.5, -1.0], [1.0, 0.04, 1.0], 1, [0.30, 0.29, 0.27], 1.0); for (x, z) in [(-0.93, -0.93), (0.93, -0.93), (0.93, 0.93), (-0.93, 0.93)] { m.block([x - 0.05, 0.0, z - 0.05], [x + 0.05, 2.55, z + 0.05], 3, STEEL, 1.0); }
    for x in [-0.90, 0.64] { m.block([x, 0.04, -0.94], [x + 0.26, 2.4, -0.92], 4, [0.35, 0.42, 0.42], 1.0); } m.block([-0.90, 0.04, 0.92], [0.90, 2.4, 0.94], 4, [0.35, 0.42, 0.42], 1.0); for x in [-0.94, 0.92] { m.block([x, 0.04, -0.9], [x + 0.02, 2.4, 0.9], 4, [0.35, 0.42, 0.42], 1.0); } m.block([-1.05, 2.5, -1.05], [1.05, 2.72, 1.05], 2, [0.54, 0.007, 0.011], 1.0); m.block([-0.7, 2.44, -0.7], [0.7, 2.47, 0.7], 6, [1.0, 0.94, 0.82], 1.0);
    for x in [-0.66, 0.64] { m.block([x, 0.05, -0.96], [x + 0.02, 2.3, -0.94], 3, STEEL, 1.0); } m.block([-0.64, 2.28, -0.96], [0.64, 2.32, -0.94], 3, STEEL, 1.0); m.block([0.74, 1.0, -0.99], [0.86, 1.3, -0.94], 3, [0.3; 3], 1.0); m.block([0.78, 1.12, -1.0], [0.82, 1.16, -0.98], 6, [0.1, 0.5, 1.0], 1.0);
    m.sign(Vec3::new(0.0, 2.95, -1.0), Vec3::NEG_Z, 0.2, None); m.sign(Vec3::new(0.0, 2.95, -0.98), Vec3::Z, 0.2, None); (m.v, m.i)
}
/// The tall red sign by itself.
pub fn totem() -> (Vec<V>, Vec<u32>) { let mut m = Mesh { v: Vec::new(), i: Vec::new() }; m.block([-0.29, 0.1, -0.08], [0.29, 3.3, 0.08], 2, [0.54, 0.007, 0.011], 1.0); m.block([-0.31, -0.3, -0.095], [0.31, 0.1, 0.095], 3, [0.2; 3], 1.0); for s in [-1.0f32, 1.0] { m.sign(Vec3::new(0.0, 2.88, s * 0.086), Vec3::new(0.0, 0.0, s), 0.23, Some(RED)); } (m.v, m.i) }

#[cfg(test)]
mod tests {
    use super::*;
    type Face = ([Vec3; 3], Vec3, u32, [u8; 4]);
    fn faces(v: &[V], i: &[u32]) -> Vec<Face> { i.chunks_exact(3).filter_map(|t| { let q = [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].pos)); let n = (q[1] - q[0]).cross(q[2] - q[0]); let a = &v[t[0] as usize]; let own = Vec3::from([0, 8, 16].map(|s| (a.nm >> s) as u8 as i8 as f32)); (n.length() > 2e-5).then(|| (q, n.normalize() * if n.dot(own) < 0.0 { -1.0 } else { 1.0 }, a.nm >> 24, bytemuck::cast(a.col))) }).collect() }
    fn area(l: &[[f32; 2]]) -> f32 { (0..l.len()).map(|i| { let (a, b) = (l[i], l[(i + 1) % l.len()]); a[0] * b[1] - a[1] * b[0] }).sum::<f32>() / 2.0 }
    /// How much of two triangles in one plane lies over each other.
    fn over(a: &Face, b: &Face) -> f32 {
        let x = a.1.any_orthonormal_vector(); let y = a.1.cross(x); let flat = |q: &[Vec3; 3]| { let mut l: Vec<[f32; 2]> = q.iter().map(|p| [(*p - a.0[0]).dot(x), (*p - a.0[0]).dot(y)]).collect(); if area(&l) < 0.0 { l.reverse(); } l }; let (mut p, c) = (flat(&a.0), flat(&b.0));
        for k in 0..3 { let (s, e) = (c[k], c[(k + 1) % 3]); let side = |q: [f32; 2]| (e[0] - s[0]) * (q[1] - s[1]) - (e[1] - s[1]) * (q[0] - s[0]); let mut out = Vec::new(); for i in 0..p.len() { let (m, n) = (p[i], p[(i + 1) % p.len()]); let (u, w) = (side(m), side(n)); if u >= 0.0 { out.push(m); } if (u >= 0.0) != (w >= 0.0) { let t = u / (u - w); out.push([m[0] + (n[0] - m[0]) * t, m[1] + (n[1] - m[1]) * t]); } } p = out; if p.len() < 3 { return 0.0; } } area(&p)
    }
    fn clash(l: &[(&str, Face)], of: &str, bad: &mut Vec<String>) {
        for a in 0..l.len() { for b in a + 1..l.len() { let (p, q) = (&l[a], &l[b]); if p.1.1.dot(q.1.1) < 0.9995 || (p.1.0[0] - q.1.0[0]).dot(p.1.1).abs() > 0.0015 || p.1.2 == q.1.2 && p.1.3 == q.1.3 || p.0 == "rails" && q.0 == "rails" { continue; } let s = over(&p.1, &q.1); if s > 0.0008 { let c = (p.1.0[0] + p.1.0[1] + p.1.0[2]) / 3.0; bad.push(format!("{of}: {} and {}, {s:.4} m2 facing {:.1?} near {c:.2?} {:?} {:?}", p.0, q.0, p.1.1.to_array(), p.1.3, q.1.3)); } } }
    }
    /// Two surfaces in one plane flicker as one moves, for either may win: at the entrances none may, nor where the hall of the station begins.
    #[test] fn no_two_surfaces_share_a_plane() {
        let root = env!("CARGO_MANIFEST_DIR"); let mut bad = Vec::new();
        // the parapet is there only where the models have been baked
        let mut lib = crate::models::Library::default(); for i in 0..6 { let _ = lib.read(&format!("{root}/assets/small-{i}.bin"), ""); } let rails: Vec<(&str, Face)> = lib.find("metro_entrada/0").map(|k| { let r = lib.mesh[k]; faces(&lib.v[r.vo as usize..], &lib.i[r.io as usize..(r.io + r.n) as usize]) }).unwrap_or_default().into_iter().map(|f| ("rails", f)).collect();
        let all = |n: &'static str, (v, i): (Vec<V>, Vec<u32>)| faces(&v, &i).into_iter().map(move |f| (n, f)); for escalator in [false, true] { let mut l = rails.clone(); l.extend(all("well", well(escalator))); l.extend(all("stub", stub()).filter(|f| /* not what faces the earth */ !(f.1.0[0].x.abs() > WIDE - 0.02 && f.1.1.x * f.1.0[0].x > 0.9))); clash(&l, "a hall nobody knows", &mut bad); }
        let dir = format!("{root}/../public/data"); let tr = crate::transit::Transit::load(&dir).unwrap(); let mut land = crate::world::Land::load(&format!("{dir}/land.json")).unwrap(); land.even(&format!("{root}/data/ground.json")).unwrap(); let mut below = crate::under::Below::new(&dir, crate::under::Stock { series: Default::default(), on: Default::default() });
        for st in (0..tr.stations.len()) { let Some(plan) = crate::station::plan(&tr, &mut below, &land, st) else { continue }; let halls = below.halls(&tr, st).to_vec(); let hall = crate::lobby::build(&tr, &halls, plan, &serde_json::Value::Null);
            for (m, _) in &hall.plan.mouths { let w = tr.mouths[*m].well; if !w.open() { continue; } let rise = land.rise(w.x, w.z, w.yaw.sin(), -w.yaw.cos(), 2.4).clamp(-0.2, 0.2); let top = w.over(&land); let v: Vec<V> = hall.v.iter().map(|q| { let p = [q.pos[0] + hall.o[0], q.pos[1] + hall.o[1], q.pos[2] + hall.o[2]]; let [a, b] = w.local(p[0], p[2]); let (s, c) = w.yaw.sin_cos(); let n = [0, 8, 16].map(|s| (q.nm >> s) as u8 as i8 as f32 / 127.0); V { pos: [a, p[1] - top + b * rise, b], nm: nm([n[0] * c + n[2] * s, n[1], -n[0] * s + n[2] * c], q.nm >> 24), ..*q } }).collect();
                let mut l: Vec<(&str, Face)> = faces(&v, &hall.i).into_iter().filter(|f| { let (lo, hi) = (f.0[0].min(f.0[1]).min(f.0[2]), f.0[0].max(f.0[1]).max(f.0[2])); lo.x < 1.6 && hi.x > -1.6 && lo.z < FOOT + 0.6 && hi.z > FOOT - 1.0 }).map(|f| ("hall", f)).collect(); l.extend(all("well", well(w.kind == 1))); clash(&l, &tr.stations[st].name, &mut bad); } }
        assert!(bad.is_empty(), "{} pairs\n{}", bad.len(), bad.join("\n"));
    }
}
