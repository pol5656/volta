// The city seen through from above: high over the roofs the pigeon sees every line of the metro shine through the ground, the trains on their way as the timetable has them, and the names by which one finds one's way. A part of the game (game.rs) of its own.
use super::*;
use crate::render::Vein;

/// A name over the city: where on the screen, what it says, the lines that stop there, how clear it is, and what it is (0 station, 1 landmark, 2 train, 3 quarter).
pub struct Label { pub at: [f32; 2], pub text: String, pub lines: Vec<(String, u32)>, pub a: f32, pub kind: u8 }
const RAILS: [usize; 4] = [0, 1, 2, crate::transit::TRAM];
/// How wide a kind of line is drawn, in metres, when one is near.
fn wide(kind: usize) -> f32 { match kind { 0 => 9.0, 1 => 7.5, 2 => 5.0, _ => 4.0 } }

/// Every line once, though its two directions have tracks of their own, and a mark for every station.
pub fn lines(tr: &Transit, land: &Land) -> Vec<Vein> {
    let mut out = Vec::new(); for (n, line) in tr.lines.iter().enumerate().filter(|l| RAILS.contains(&l.1.kind)) {
        let _ = n; let c = rgba(hex(line.color), 1.0); let mut tracks: Vec<usize> = (0..tr.tracks.len()).filter(|k| tr.tracks[*k].lines.contains(&line.id)).collect(); tracks.sort_by(|a, b| tr.track(*b).length().total_cmp(&tr.track(*a).length())); let mut seen: HashSet<(i32, i32)> = HashSet::new(); let cell = |p: &Point| ((p.x / 20.0).floor() as i32, (p.z / 20.0).floor() as i32);
        for k in tracks { let w = tr.track(k); let long = w.length(); if long < 30.0 { continue; } let n = (long / 14.0).ceil() as usize; let way: Vec<Point> = (0..=n).map(|i| w.point(long * i as f32 / n as f32)).collect(); let known: Vec<bool> = way.iter().map(|p| { let (a, b) = cell(p); (-1..=1).any(|i| (-1..=1).any(|j| seen.contains(&(a + i, b + j)))) }).collect(); for p in &way { seen.insert(cell(p)); }
            // a stretch that is there already counts from three steps on, and joins on to it
            let mut i = 0; while i <= n { if known[i] { i += 1; continue; } let a = i; while i <= n && !known[i] { i += 1; } if i - a < 4 { continue; } let (a, b) = (a.saturating_sub(1), i.min(n)); ribbon(&way[a..=b], wide(line.kind), 1.0, c, 14.0 * a as f32, &mut out); } } }
    for s in &tr.stations { let l: Vec<&crate::transit::Line> = s.lines.iter().filter_map(|id| tr.lines.iter().find(|l| l.id == *id)).filter(|l| RAILS.contains(&l.kind)).collect(); if l.is_empty() || s.mouths.is_empty() && l.iter().all(|l| l.kind == crate::transit::TRAM) { continue; } let big = if l.len() > 1 { 15.0 } else { 11.0 }; let c = if l.len() > 1 { rgba([0.03; 3], 1.0) } else { rgba(hex(l[0].color), 1.0) }; dot([s.x, land.height(s.x, s.z) + 0.5, s.z], big, 5.0, c, &mut out); }
    out
}
fn ribbon(way: &[Point], w: f32, kind: f32, c: u32, from: f32, out: &mut Vec<Vein>) {
    let n = way.len(); if n < 2 { return; } let d = |i: usize| { let (a, b) = (&way[i.saturating_sub(1)], &way[(i + 1).min(n - 1)]); let v = [b.x - a.x, b.z - a.z]; let l = v[0].hypot(v[1]).max(1e-3); [-v[1] / l, v[0] / l] }; let mut at = from; let mut last: Option<(Vein, Vein)> = None; let long: f32 = way.windows(2).map(|q| (q[1].x - q[0].x).hypot(q[1].z - q[0].z)).sum();
    for i in 0..n { if i > 0 { at += (way[i].x - way[i - 1].x).hypot(way[i].z - way[i - 1].z); } let v = |s: f32| Vein { pos: [way[i].x, way[i].y, way[i].z], n: d(i), side: s * kind, wide: w, along: if kind > 1.5 { (at - from) / long.max(0.1) } else { at }, col: c }; let q = (v(-1.0), v(1.0)); if let Some(p) = last { out.extend([p.0, p.1, q.1, p.0, q.1, q.0]); } last = Some(q); }
}
fn dot(p: [f32; 3], r: f32, kind: f32, c: u32, out: &mut Vec<Vein>) { let v = |x: f32, y: f32| Vein { pos: p, n: [x, y], side: kind, wide: r, along: 0.0, col: c }; out.extend([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]); }

impl Game {
    /// How far the city has become clear to see through: nothing among the roofs, all of it from a hundred metres up.
    pub fn clear_view(&self) -> f32 { if let Some(x) = self.sinking() { return (x * std::f32::consts::PI).sin().powf(0.6); } if self.mode != Mode::Fly || self.film.is_some() || self.follow().is_some() || self.talk.is_some() || self.fun.snap.is_some() { return 0.0; } let k = ((self.cam.pos.y - self.land.height(self.cam.pos.x, self.cam.pos.z) - 50.0) / 55.0).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
    /// The trains as they are at this moment.
    pub fn see_through(&mut self, gpu: &mut Gpu, vp: &Mat4) {
        let k = self.clear_view(); gpu.veil = k; self.labels.clear(); if k <= 0.0 { return; } if !gpu.has_veins() { gpu.set_veins(&lines(&self.tr, &self.land)); }
        let now = self.clock.t; let eye = self.cam.pos; let mut out = Vec::new(); let mut dots = Vec::new(); let mut named: Vec<(f32, Vec3, String, Vec<(String, u32)>, u8)> = Vec::new();
        for r in &self.tr.live { let line = self.tr.line(*r); if !RAILS.contains(&line.kind) { continue; } let Some(q) = self.tr.state(*r, now) else { continue }; let nose = self.tr.place(*r, q.m, 0.0); let p = Vec3::new(nose.x, nose.y, nose.z); let d = p.distance(eye); let c = rgba(hex(line.color), 1.0); let long = line.length.max(16.0); if d < 5000.0 { let way: Vec<Point> = (0..=6).map(|i| self.tr.place(*r, q.m, long * (1.0 - i as f32 / 6.0))).collect(); ribbon(&way, wide(line.kind) * 1.5, 2.0, c, 0.0, &mut out); } dot(p.to_array(), 9.0, 6.0, c, &mut dots); if d < 1500.0 { named.push((d, p, if d < 750.0 { self.tr.pattern(*r).to.clone() } else { String::new() }, vec![(line.id.clone(), line.color)], 2)); } }
        out.extend(dots); gpu.set_live(&out); if self.bare || k < 0.3 || self.sinking().is_some() { return; }
        for s in &self.tr.stations { let d = (s.x - eye.x).hypot(s.z - eye.z); if d > 2100.0 || s.mouths.is_empty() { continue; } let l: Vec<(String, u32)> = s.lines.iter().filter_map(|id| self.tr.lines.iter().find(|l| l.id == *id && RAILS.contains(&l.kind))).map(|l| (l.id.clone(), l.color)).collect(); if l.is_empty() { continue; } named.push((d * if l.len() > 1 { 0.8 } else { 1.0 }, Vec3::new(s.x, self.land.height(s.x, s.z), s.z), s.name.clone(), l, 0)); }
        for m in &self.marks { let d = (m.at[0] - eye.x).hypot(m.at[2] - eye.z); if d > 3200.0 || m.name.is_empty() || m.r < 16.0 { continue; } let high = m.far.map_or(12.0, |f| gpu.ranges[f].h).min(180.0); named.push((d * 40.0 / (m.r + 20.0).min(120.0) + 150.0, Vec3::from(m.at) + Vec3::Y * high, crate::lang::known(&m.name).to_string(), Vec::new(), 1)); }
        let up = eye.y - self.land.height(eye.x, eye.z); if up > 90.0 { for (x, z, name) in &self.streets.net.hoods { let d = (x - eye.x).hypot(z - eye.z); if d < 4500.0 { named.push((d * 0.45, Vec3::new(*x, self.land.height(*x, *z) + 20.0, *z), name.to_uppercase(), Vec::new(), 3)); } } }
        // the nearest first; a name that would lie on another one is left out
        named.sort_by(|a, b| a.0.total_cmp(&b.0)); let size = gpu.size.map(|v| v as f32); let u = size[1] / 1080.0; let mut taken: Vec<[f32; 4]> = vec![[0.0, size[1] - 260.0 * u, 420.0 * u, size[1]], [size[0] - 420.0 * u, 0.0, size[0], 130.0 * u], [size[0] / 2.0 - 150.0 * u, size[1] / 2.0 - 20.0 * u, size[0] / 2.0 + 150.0 * u, size[1] / 2.0 + 260.0 * u]]; let mut left = [16, 9, 14, 7];
        for (_, p, text, l, kind) in named { if left[kind as usize] == 0 { continue; } let c = *vp * (p - eye).extend(1.0); if c.w < 5.0 { continue; } let at = [(c.x / c.w * 0.5 + 0.5) * size[0], (0.5 - c.y / c.w * 0.5) * size[1]]; if at[0] < 30.0 * u || at[0] > size[0] - 30.0 * u || at[1] < 50.0 * u || at[1] > size[1] - 20.0 * u { continue; } let z = [15.0, 16.0, 13.0, 21.0][kind as usize] * u; let w = self.letters.wide(&text, z) / 2.0 + l.len() as f32 * 13.0 * u + 12.0 * u; let b = [at[0] - w, at[1] - 44.0 * u, at[0] + w, at[1] - 8.0 * u]; if taken.iter().any(|t| b[0] < t[2] && b[2] > t[0] && b[1] < t[3] && b[3] > t[1]) { continue; } taken.push(b); left[kind as usize] -= 1; let d = c.w; let far = [2000.0, 3200.0, 1500.0, 4500.0][kind as usize]; self.labels.push(Label { at, text, lines: l, a: ((k - 0.3) / 0.7) * ((far - d) / (far * 0.25)).clamp(0.0, 1.0), kind }); }
    }
}
