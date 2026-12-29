// What is written over the picture: letters from one sheet, plain shapes, and the map drawn from the street network.
use crate::render::{HudV, T};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use std::collections::HashMap;

pub const SHEET: u32 = 1024; const PX: f32 = 56.0;
#[derive(Clone, Copy)] struct Glyph { uv: [f32; 4], at: [f32; 4], go: f32 }
pub struct Letters { pub sheet: Vec<u8>, by: HashMap<char, Glyph>, up: f32 }
impl Letters {
    pub fn new(font: &[u8]) -> Result<Letters, String> {
        let f = FontRef::try_from_slice(font).map_err(|e| e.to_string())?; let s = f.as_scaled(PxScale::from(PX)); let mut sheet = vec![0u8; (SHEET * SHEET) as usize]; for y in 0..4 { for x in 0..4 { sheet[y * SHEET as usize + x] = 255; } } let (mut x, mut y, mut row, mut by) = (8u32, 0u32, 0u32, HashMap::new());
        for c in (' '..='~').chain('\u{a0}'..='\u{ff}').chain("ŀĿœŒ–—‘’“”…•€→←↑↓√".chars()) { let id = f.glyph_id(c); let go = s.h_advance(id) / PX; let Some(o) = f.outline_glyph(id.with_scale(PX)) else { by.insert(c, Glyph { uv: [0.0; 4], at: [0.0; 4], go }); continue }; let b = o.px_bounds(); let (w, h) = (b.width().ceil() as u32, b.height().ceil() as u32); if x + w + 2 > SHEET { x = 0; y += row + 2; row = 0; } if y + h + 2 > SHEET { break; } row = row.max(h); o.draw(|i, j, a| { let (i, j) = (x + i, y + j); if i < SHEET && j < SHEET { sheet[(j * SHEET + i) as usize] = (a * 255.0) as u8; } }); let q = SHEET as f32; by.insert(c, Glyph { uv: [x as f32 / q, y as f32 / q, (x + w) as f32 / q, (y + h) as f32 / q], at: [b.min.x / PX, b.min.y / PX, (b.min.x + w as f32) / PX, (b.min.y + h as f32) / PX], go }); x += w + 2; }
        Ok(Letters { sheet, by, up: s.ascent() / PX })
    }
    /// Writes in the world: the middle of the line, and the way it is read.
    pub fn write(&self, t: &str, size: f32, at: [f32; 3], dir: [f32; 3], col: u32, out: &mut Vec<T>) { let mut x = -self.wide(t, size) / 2.0; for c in t.chars() { let Some(g) = self.by.get(&c) else { continue }; if g.uv[2] > 0.0 { let q = |a: f32, b: f32, u: usize, v: usize| T { pos: [at[0] + dir[0] * (x + a * size), at[1] - b * size, at[2] + dir[2] * (x + a * size)], uv: [g.uv[u], g.uv[v]], col }; let [a, b, c, d] = g.at; out.extend([q(a, b, 0, 1), q(c, b, 2, 1), q(c, d, 2, 3), q(a, b, 0, 1), q(c, d, 2, 3), q(a, d, 0, 3)]); } x += g.go * size; } }
    pub fn wide(&self, t: &str, size: f32) -> f32 { t.chars().filter_map(|c| self.by.get(&c)).map(|g| g.go * size).sum() }
}
/// Collects shapes in dots from the top left corner.
pub struct Pen<'a> { pub l: &'a Letters, pub w: f32, pub h: f32, pub out: &'a mut Vec<HudV> }
impl Pen<'_> {
    fn v(&mut self, p: [f32; 2], uv: [f32; 2], col: [f32; 4]) { self.out.push(HudV { p: [p[0] / self.w * 2.0 - 1.0, 1.0 - p[1] / self.h * 2.0], uv, col }); }
    pub fn quad(&mut self, q: [[f32; 2]; 4], col: [f32; 4]) { let u = [1.5 / SHEET as f32; 2]; for i in [0, 1, 2, 0, 2, 3] { self.v(q[i], u, col); } }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) { self.quad([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], col); }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, col: [f32; 4]) { let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l = dx.hypot(dy).max(1e-4); let (nx, ny) = (-dy / l * w / 2.0, dx / l * w / 2.0); self.quad([[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]], col); }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, col: [f32; 4]) { let n = 40; let u = [1.5 / SHEET as f32; 2]; for i in 0..n { let a = |i: i32| { let t = i as f32 / n as f32 * std::f32::consts::TAU; [x + t.cos() * r, y + t.sin() * r] }; self.v([x, y], u, col); self.v(a(i), u, col); self.v(a(i + 1), u, col); } }
    pub fn text(&mut self, x: f32, y: f32, size: f32, t: &str, col: [f32; 4]) { let mut at = x; for c in t.chars() { let Some(g) = self.l.by.get(&c).copied() else { continue }; if g.uv[2] > 0.0 { let (x0, y0, x1, y1) = (at + g.at[0] * size, y + (g.at[1] + self.l.up * 0.0) * size, at + g.at[2] * size, y + g.at[3] * size); for (p, u) in [([x0, y0], [0, 1]), ([x1, y0], [2, 1]), ([x1, y1], [2, 3]), ([x0, y0], [0, 1]), ([x1, y1], [2, 3]), ([x0, y1], [0, 3])] { self.v(p, [g.uv[u[0]], g.uv[u[1]]], col); } } at += g.go * size; } }
    /// White letters with a soft edge, so that they can be read over anything.
    pub fn title(&mut self, x: f32, y: f32, size: f32, t: &str, a: f32) { for (dx, dy) in [(1.5, 1.5), (-1.0, 1.0), (1.0, -1.0), (0.0, 2.0)] { self.text(x + dx, y + dy, size, t, [0.0, 0.0, 0.0, 0.35 * a]); } self.text(x, y, size, t, [1.0, 1.0, 1.0, a]); }
}
