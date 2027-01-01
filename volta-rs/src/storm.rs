// The weather: when it clouds over, rains and thunders, and what lightning does. The same for everybody at the same hour of the same day. A part of the game (game.rs) of its own.
use super::*;
use crate::world::hash;

/// Where the clouds lie, in metres above the sea: see cloud.wgsl.
pub const CLOUDS: [f32; 2] = [640.0, 1010.0];
/// How much of the sky is clouds, how hard it rains, how much it thunders, all from 0 to 1.
#[derive(Clone, Copy, Default, Debug, PartialEq)] pub struct Sky { pub cover: f32, pub rain: f32, pub storm: f32 }
/// A flash: where it struck, when, whether it came down to the ground, and its strokes (seconds after the first, how bright).
struct Bolt { at: [f32; 2], t: f64, ground: bool, seed: f32, strokes: Vec<(f32, f32)> }
#[derive(Default)] pub struct Storm { bolts: Vec<Bolt>, wait: f32, n: i32 }

/// Barcelona has some fifty wet days a year, and it seldom rains for long: showers of a quarter of an hour, more of them in autumn, and hardly any in July.
pub fn forecast(t: f64) -> Sky {
    let day = (t / 86400.0).floor(); let month = crate::clock::date(day as i64).1 as usize; let often = [0.26, 0.26, 0.32, 0.36, 0.32, 0.20, 0.12, 0.26, 0.42, 0.44, 0.36, 0.28][(month + 11) % 12]; let thunder = [0.08, 0.08, 0.15, 0.2, 0.3, 0.45, 0.6, 0.6, 0.5, 0.35, 0.2, 0.1][(month + 11) % 12];
    // days differ: a clear one, one with clouds that come and go
    let of = |d: i32| 0.14 + 0.44 * hash(d, 71); let (d, u) = (day as i32, (t / 86400.0).fract() as f32); let fair = of(d) + (of(d + 1) - of(d)) * u; let slow = ((t / 2700.0) % 6283.0) as f32; let mut s = Sky { cover: (fair + 0.07 * slow.sin() + 0.05 * (slow * 2.7 + 1.0).sin()).clamp(0.08, 0.66), rain: 0.0, storm: 0.0 };
    let slot = (t / 4200.0).floor() as i32; for k in slot - 1..=slot + 1 { let h = |j| hash(k, 400 + j); if h(4) > often { continue; } let long = 480.0 + 900.0 * h(1); let from = k as f64 * 4200.0 + (h(2) * (4200.0 - long)) as f64; let (a, b) = ((t - from) as f32, (from + long as f64 - t) as f32); let hard = 0.42 + 0.58 * h(3);
        let near = ((a + 700.0) / 700.0).min((b + 600.0) / 600.0).clamp(0.0, 1.0); let near = near * near * (3.0 - 2.0 * near); s.cover += (1.0 - s.cover) * near; if a > 0.0 && b > 0.0 { let r = (a / 110.0).min(b / 160.0).min(1.0) * hard * (0.82 + 0.18 * (a * 0.011).sin()); s.rain = s.rain.max(r); if h(5) < thunder { s.storm = s.storm.max(((a - 60.0) / 120.0).min((b - 60.0) / 120.0).clamp(0.0, 1.0) * (0.5 + 0.5 * h(6))); } } } s
}

impl Game {
    /// The sky as it should be now: as somebody asked for it, or as it comes.
    pub fn wanted(&self) -> Sky { let f = forecast(self.clock.t); match self.sky { Some(true) => Sky { cover: 1.0, rain: 1.0, storm: if self.thunder && self.flake != Some(true) { 0.9 } else { 0.0 } }, Some(false) => Sky { cover: if f.rain > 0.0 || f.cover > 0.66 { 0.45 } else { f.cover }, rain: 0.0, storm: 0.0 }, None => Sky { storm: if self.snows() { 0.0 } else { f.storm }, ..f } } }
    /// It rains or it does not, at once: for a new hour of the day.
    pub fn set_weather(&mut self) { let w = self.wanted(); self.rain = w.rain; self.cover = w.cover; let snows = self.snows(); self.snow = snows as i32 as f32; self.white = if snows && w.rain > 0.0 { 1.0 } else if self.sky.is_none() && self.snowed() { 0.55 } else { 0.0 }; self.storm = Storm::default(); }
    pub fn weather(&mut self, dt: f32) {
        self.clothe(); self.year = crate::year::Year::at(&self.clock); if self.wanted().rain > 0.0 { self.snow += (self.snows() as i32 as f32 - self.snow).clamp(-dt * 0.3, dt * 0.3); } self.white = (self.white + if self.rain > 0.3 && self.snow > 0.5 { dt / 45.0 } else { -dt / 400.0 - self.wet() * dt / 30.0 }).clamp(0.0, 1.0);
        let summer = (6..=9).contains(&crate::clock::date(self.clock.today()).1); self.hot = summer && (12.0..18.5).contains(&self.clock.hour()) && self.rain < 0.1; let w = self.wanted(); let k = if self.sky.is_some() { 0.16 } else { 0.05 } * dt; self.cover += (w.cover - self.cover).clamp(-k, k); let to = if self.cover > w.cover - 0.25 { w.rain } else { 0.0 }; self.rain += (to - self.rain).clamp(-dt * 0.12, dt * 0.12);
        let now = self.time; let s = &mut self.storm; s.bolts.retain(|b| now - b.t < 3.0); if w.storm <= 0.0 || self.rain < 0.12 { s.wait = 3.0; return; }
        s.wait -= dt; if s.wait > 0.0 { return; } s.n += 1; let n = s.n; let r = |j| hash(n, 900 + j); s.wait = (5.0 - 20.0 * (1.0 - r(0)).max(0.02).ln()) / (0.4 + w.storm); let far = 450.0 + 7500.0 * r(1).powf(1.35); let a = r(2) * std::f32::consts::TAU; let ground = r(3) < 0.55; let mut strokes = vec![(0.0, 0.6 + 0.4 * r(4))]; let mut t = 0.0; for j in 0..(r(5) * 4.0) as i32 { t += 0.045 + 0.11 * r(10 + j); strokes.push((t, 0.35 + 0.65 * r(20 + j))); }
        let at = [self.at[0] + a.sin() * far, self.at[1] - a.cos() * far]; s.bolts.push(Bolt { at, t: now, ground, seed: r(6) * 97.0, strokes }); let pan = bike::angle_to(self.cam.yaw, a).sin(); let inside = self.deep.is_some(); let shut = matches!(self.me.on, Where::Room | Where::Under(_)) && self.mode == Mode::Foot;
        if let Some(s) = self.sound.as_mut().filter(|_| !inside) { s.thunder(far, ground, n, pan * 0.5, Vec3::new(at[0], self.cam.pos.y + far * 0.35, at[1]), if shut { 0.35 } else { 1.0 }); }
    }
    /// Lightning, now, so many metres ahead: to look at.
    pub fn strike_at(&mut self, far: f32) { let (a, p) = (self.cam.yaw + 0.12, self.cam.pos); self.storm.bolts.push(Bolt { at: [p.x + a.sin() * far, p.z - a.cos() * far], t: self.time - 0.005, ground: true, seed: 11.0 + far * 0.01, strokes: vec![(0.0, 1.0)] }); if let Some(s) = &mut self.sound { s.thunder(far, true, far as i32, 0.0, p + Vec3::new(a.sin(), 0.35, -a.cos()) * far, 1.0); } }
    /// What lightning adds to the light now, and the flash that is brightest: where, which shape, how bright, whether it is to be seen as a line.
    pub fn flash(&self) -> (f32, [f32; 4], bool) {
        let mut all = 0.0; let mut best = ([0.0; 4], false); for b in &self.storm.bolts { let u = (self.time - b.t) as f32; let k: f32 = b.strokes.iter().filter(|s| u >= s.0).map(|s| s.1 * (-(u - s.0) / 0.055).exp() + 0.12 * s.1 * (-(u - s.0) / 0.25).exp()).sum(); let (dx, dz) = (b.at[0] - self.cam.pos.x, b.at[1] - self.cam.pos.z); let d = dx.hypot(dz) / 1000.0; all += k / (1.0 + d * d * 0.16); if k > best.0[3] { best = ([dx, dz, b.seed, k], b.ground); } } (all, best.0, best.1)
    }
    /// The light with the flash in it. Over the clouds it does not rain.
    pub fn light_now(&self) -> Light { let mut l = self.light; let f = self.flash().0 * (0.10 + 0.55 * (1.0 - l.night)); let c = [0.80, 0.88, 1.0]; for q in 0..3 { l.zen[q] += c[q] * f; l.hor[q] += c[q] * f * 0.9; } l }
    /// How far the camera is out of the weather: 0 below the clouds, 1 above them.
    pub fn over_clouds(&self) -> f32 { let k = ((self.cam.pos.y - CLOUDS[0] - 120.0) / (CLOUDS[1] - CLOUDS[0] - 120.0)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
}

/// Thunder as it comes to be: every piece of a crooked channel five kilometres long bangs at once, and what is further away is heard later. Near, that is a crack and then a roll; far off, only the low part of it is left.
pub fn clap(far: f32, ground: bool, n: i32, rate: f32) -> Vec<f32> {
    let r = |j: i32| hash(n.wrapping_mul(31), j); let mut p = Vec3::new(far, if ground { 0.0 } else { 900.0 }, 0.0); let mut dir = Vec3::Y; let mut l: Vec<(f32, f32, f32)> = Vec::new(); let step = 9.0; let mut lean = Vec3::new(r(1) - 0.5, 0.0, r(2) - 0.5);
    for k in 0..620 { let j = |q: i32| r(100 + k * 3 + q) - 0.5; if k % 40 == 0 { lean = Vec3::new(j(0), if k > 90 { 0.05 } else { 0.9 }, j(1)) * 2.0; } dir = (dir * 0.55 + Vec3::new(j(0), j(1) * 0.6, j(2)) * 1.7 + lean * 0.35).normalize_or_zero(); p += dir * step; p.y = p.y.clamp(0.0, 2600.0); let d = p.length(); let across = 1.0 - (dir.dot(p / d)).powi(2); l.push((d / 340.0, (0.15 + across) / d * (0.5 + r(4000 + k)), d)); }
    let first = l.iter().map(|q| q.0).fold(f32::MAX, f32::min); let last = l.iter().map(|q| q.0).fold(0.0, f32::max); let len = ((last - first + 3.5) * rate) as usize; let mut v = vec![0.0f32; len];
    for (t, g, d) in &l { let at = ((t - first) * rate) as usize; let m = ((0.0022 + d * 0.0000016) * rate).max(4.0) as usize; for i in 0..m { if let Some(s) = v.get_mut(at + i) { *s += g * (1.0 - 2.0 * i as f32 / m as f32); } } }
    // the air takes the high part away, the more so the further it comes
    let km = far / 1000.0; let k = 1.0 - (-std::f32::consts::TAU * (5200.0 / (1.0 + km * km * 2.2)).max(110.0) / rate).exp(); for _ in 0..2 { let mut y = 0.0; for s in v.iter_mut() { y += (*s - y) * k; *s = y; } }
    // hills and houses give it back
    let dry = v.clone(); for (j, (t, g)) in [(0.31, 0.5), (0.67, 0.42), (1.13, 0.34), (1.71, 0.26), (2.4, 0.18)].into_iter().enumerate() { let at = ((t + 0.2 * r(50 + j as i32)) * rate) as usize; let mut y = 0.0; let k = 1.0 - (-std::f32::consts::TAU * 420.0 / rate).exp(); for i in at..len { y += (dry[i - at] - y) * k; v[i] += y * g * 1.6; } }
    let (mut lo, k) = (0.0, 1.0 - (-std::f32::consts::TAU * 24.0 / rate).exp()); for s in v.iter_mut() { lo += (*s - lo) * k; *s -= lo; } let most = v.iter().fold(1e-9f32, |a, b| a.max(b.abs())); let end = (0.9 * rate) as usize; for (i, s) in v.iter_mut().enumerate() { let x = *s / most * 2.4; *s = x / (1.0 + x.abs()) * 1.3 * ((len - i) as f32 / end as f32).min(1.0); } v
}
