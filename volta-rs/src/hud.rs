// What is written over the picture: letters from one sheet, plain shapes, and the map drawn from the street network.
use crate::render::{HudV, T};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use std::collections::HashMap;

pub const SHEET: u32 = 1024; const PX: f32 = 56.0;
#[derive(Clone, Copy)] struct Glyph { uv: [f32; 4], at: [f32; 4], go: f32 }
pub struct Letters { pub sheet: Vec<u8>, pub icons: HashMap<String, [f32; 4]>, by: HashMap<char, Glyph>, up: f32 }
impl Letters {
    pub fn new(font: &[u8], icons: (&[String], &[u8])) -> Result<Letters, String> {
        let f = FontRef::try_from_slice(font).map_err(|e| e.to_string())?; let s = f.as_scaled(PxScale::from(PX)); let mut sheet = vec![0u8; (SHEET * SHEET) as usize]; for y in 0..4 { for x in 0..4 { sheet[y * SHEET as usize + x] = 255; } } let (mut x, mut y, mut row, mut by) = (8u32, 0u32, 0u32, HashMap::new());
        for c in (' '..='~').chain('\u{a0}'..='\u{ff}').chain("ŀĿœŒ–—‘’“”…•€→←↑↓√".chars()) { let id = f.glyph_id(c); let go = s.h_advance(id) / PX; let Some(o) = f.outline_glyph(id.with_scale(PX)) else { by.insert(c, Glyph { uv: [0.0; 4], at: [0.0; 4], go }); continue }; let b = o.px_bounds(); let (w, h) = (b.width().ceil() as u32, b.height().ceil() as u32); if x + w + 2 > SHEET { x = 0; y += row + 2; row = 0; } if y + h + 2 > SHEET { break; } row = row.max(h); o.draw(|i, j, a| { let (i, j) = (x + i, y + j); if i < SHEET && j < SHEET { sheet[(j * SHEET + i) as usize] = (a * 255.0) as u8; } }); let q = SHEET as f32; by.insert(c, Glyph { uv: [x as f32 / q, y as f32 / q, (x + w) as f32 / q, (y + h) as f32 / q], at: [b.min.x / PX, b.min.y / PX, (b.min.x + w as f32) / PX, (b.min.y + h as f32) / PX], go }); x += w + 2; }
        const I: u32 = 64; let mut at = HashMap::new(); x = 0; y += row + 2; for (k, n) in icons.0.iter().enumerate() { if x + I + 2 > SHEET { x = 0; y += I + 2; } if y + I > SHEET { return Err("the letter sheet is full".into()); } let d = &icons.1[k * (I * I) as usize..]; for j in 0..I { for i in 0..I { sheet[((y + j) * SHEET + x + i) as usize] = d[(j * I + i) as usize]; } } let q = SHEET as f32; at.insert(n.clone(), [x as f32 / q, y as f32 / q, (x + I) as f32 / q, (y + I) as f32 / q]); x += I + 2; }
        Ok(Letters { sheet, icons: at, by, up: s.ascent() / PX })
    }
    /// Writes in the world: the middle of the line, and the way it is read.
    pub fn write(&self, t: &str, size: f32, at: [f32; 3], dir: [f32; 3], col: u32, out: &mut Vec<T>) { let mut x = -self.wide(t, size) / 2.0; for c in t.chars() { let Some(g) = self.by.get(&c) else { continue }; if g.uv[2] > 0.0 { let q = |a: f32, b: f32, u: usize, v: usize| T { pos: [at[0] + dir[0] * (x + a * size), at[1] - b * size, at[2] + dir[2] * (x + a * size)], uv: [g.uv[u], g.uv[v]], col }; let [a, b, c, d] = g.at; out.extend([q(a, b, 0, 1), q(c, b, 2, 1), q(c, d, 2, 3), q(a, b, 0, 1), q(c, d, 2, 3), q(a, d, 0, 3)]); } x += g.go * size; } }
    pub fn wide(&self, t: &str, size: f32) -> f32 { t.chars().filter_map(|c| self.by.get(&c)).map(|g| g.go * size).sum() }
}
/// Collects shapes in dots from the top left corner.
pub struct Pen<'a> { pub l: &'a Letters, pub w: f32, pub h: f32, pub out: &'a mut Vec<HudV> }
impl Pen<'_> {
    fn v(&mut self, p: [f32; 2], uv: [f32; 2], col: [f32; 4]) { self.out.push(HudV { p: [p[0] / self.w * 2.0 - 1.0, 1.0 - p[1] / self.h * 2.0], uv, col, q: [0.0; 4] }); }
    /// A shape measured from its own middle, so that its edge is soft at any size. ax: the way of its width.
    fn shape(&mut self, mid: [f32; 2], ax: [f32; 2], half: [f32; 2], r: f32, kind: f32, a: [f32; 4], b: [f32; 4]) { let g = if kind < 0.0 { 0.0 } else { 1.0 }; let q = [half[0], half[1], r.min(half[0]).min(half[1]), kind]; for k in [0, 1, 2, 0, 2, 3] { let (sx, sy) = ([-1.0f32, 1.0, 1.0, -1.0][k], [-1.0f32, -1.0, 1.0, 1.0][k]); let l = [sx * (half[0] + g), sy * (half[1] + g)]; let p = [mid[0] + ax[0] * l[0] - ax[1] * l[1], mid[1] + ax[1] * l[0] + ax[0] * l[1]]; self.out.push(HudV { p: [p[0] / self.w * 2.0 - 1.0, 1.0 - p[1] / self.h * 2.0], uv: l, col: if sy < 0.0 { a } else { b }, q }); } }
    pub fn quad(&mut self, q: [[f32; 2]; 4], col: [f32; 4]) { let u = [1.5 / SHEET as f32; 2]; for i in [0, 1, 2, 0, 2, 3] { self.v(q[i], u, col); } }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) { self.quad([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], col); }
    pub fn round(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: [f32; 4]) { self.shape([x + w / 2.0, y + h / 2.0], [1.0, 0.0], [w / 2.0, h / 2.0], r, 1.0, col, col); }
    pub fn fall(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, a: [f32; 4], b: [f32; 4]) { self.shape([x + w / 2.0, y + h / 2.0], [1.0, 0.0], [w / 2.0, h / 2.0], r, 1.0, a, b); }
    pub fn ring(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, thick: f32, col: [f32; 4]) { self.shape([x + w / 2.0, y + h / 2.0], [1.0, 0.0], [w / 2.0, h / 2.0], r, 2.0 + thick, col, col); }
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, soft: f32, a: f32) { let c = [0.0, 0.0, 0.0, a]; self.shape([x + w / 2.0, y + h / 2.0], [1.0, 0.0], [w / 2.0 + soft, h / 2.0 + soft], soft * 1.6, -soft * 1.9, c, c); }
    /// A dark plate with a soft shadow, for whatever has to be read over the picture.
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) { self.shadow(x, y + r * 0.25, w, h, r * 0.9, 0.42); self.fall(x, y, w, h, r, [0.13, 0.14, 0.165, 0.86], [0.085, 0.095, 0.115, 0.90]); }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, col: [f32; 4]) { let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l = dx.hypot(dy).max(1e-4); self.shape([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [dx / l, dy / l], [l / 2.0 + w / 2.0, w / 2.0], w / 2.0, 1.0, col, col); }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, col: [f32; 4]) { self.shape([x, y], [1.0, 0.0], [r, r], r, 1.0, col, col); }
    /// A snowflake: three strokes, each with its small branches.
    pub fn flake(&mut self, x: f32, y: f32, r: f32, col: [f32; 4]) { for k in 0..6 { let a = k as f32 * std::f32::consts::FRAC_PI_3; let mut line = |p: [f32; 2], q: [f32; 2]| { let (dx, dy) = (q[0] - p[0], q[1] - p[1]); let l = dx.hypot(dy).max(0.01); let (nx, ny) = (-dy / l * r * 0.07, dx / l * r * 0.07); self.quad([[p[0] - nx, p[1] - ny], [q[0] - nx, q[1] - ny], [q[0] + nx, q[1] + ny], [p[0] + nx, p[1] + ny]], col); }; let at = |a: f32, d: f32, from: [f32; 2]| [from[0] + a.sin() * d * r, from[1] - a.cos() * d * r]; let c = [x, y]; line(c, at(a, 1.0, c)); let m = at(a, 0.58, c); for s in [-0.8, 0.8] { line(m, at(a + s, 0.32, m)); } } }
    pub fn icon(&mut self, name: &str, x: f32, y: f32, size: f32, col: [f32; 4]) { let Some(&u) = self.l.icons.get(name) else { return }; let h = size / 2.0; for (sx, sy, a, b) in [(-1.0, -1.0, 0, 1), (1.0, -1.0, 2, 1), (1.0, 1.0, 2, 3), (-1.0, -1.0, 0, 1), (1.0, 1.0, 2, 3), (-1.0, 1.0, 0, 3)] { self.v([x + sx * h, y + sy * h], [u[a], u[b]], col); } }
    /// A sign of the map: a disc of its colour with a white rim and a drawing.
    pub fn sign(&mut self, name: &str, x: f32, y: f32, r: f32, c: [f32; 4], ink: [f32; 4]) { self.shadow(x - r, y - r * 0.85, r * 2.0, r * 2.0, r * 0.35, 0.4 * c[3]); self.disc(x, y, r, [1.0, 1.0, 1.0, c[3]]); self.disc(x, y, r * 0.86, c); self.icon(name, x, y, r * 1.42, ink); }
    pub fn centred(&mut self, x: f32, y: f32, size: f32, t: &str, col: [f32; 4]) { let a = self.l.wide(t, size); self.text(x - a / 2.0, y, size, t, col); }
    pub fn right(&mut self, x: f32, y: f32, size: f32, t: &str, a: f32) { let l = self.l.wide(t, size); self.title(x - l, y, size, t, a); }
    pub fn text(&mut self, x: f32, y: f32, size: f32, t: &str, col: [f32; 4]) { let mut at = x; for c in t.chars() { let Some(g) = self.l.by.get(&c).copied() else { continue }; if g.uv[2] > 0.0 { let (x0, y0, x1, y1) = (at + g.at[0] * size, y + (g.at[1] + self.l.up * 0.0) * size, at + g.at[2] * size, y + g.at[3] * size); for (p, u) in [([x0, y0], [0, 1]), ([x1, y0], [2, 1]), ([x1, y1], [2, 3]), ([x0, y0], [0, 1]), ([x1, y1], [2, 3]), ([x0, y1], [0, 3])] { self.v(p, [g.uv[u[0]], g.uv[u[1]]], col); } } at += g.go * size; } }
    /// Letters along any line.
    pub fn along(&mut self, at: [f32; 2], d: [f32; 2], size: f32, t: &str, col: [f32; 4]) { let mut x = 0.0; for c in t.chars() { let Some(g) = self.l.by.get(&c).copied() else { continue }; if g.uv[2] > 0.0 { for (a, b, u, v) in [(0, 1, 0, 1), (2, 1, 2, 1), (2, 3, 2, 3), (0, 1, 0, 1), (2, 3, 2, 3), (0, 3, 0, 3)] { let (p, q) = (x + g.at[a] * size, g.at[b] * size); self.v([at[0] + d[0] * p - d[1] * q, at[1] + d[1] * p + d[0] * q], [g.uv[u], g.uv[v]], col); } } x += g.go * size; } }
    /// White letters with a soft edge, so that they can be read over anything.
    pub fn title(&mut self, x: f32, y: f32, size: f32, t: &str, a: f32) { for (dx, dy) in [(1.5, 1.5), (-1.0, 1.0), (1.0, -1.0), (0.0, 2.0)] { self.text(x + dx, y + dy, size, t, [0.0, 0.0, 0.0, 0.35 * a]); } self.text(x, y, size, t, [1.0, 1.0, 1.0, a]); }
}
