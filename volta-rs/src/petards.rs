// Firecrackers: the stalls that sell them in the two weeks before Sant Joan, where the town hall lets them stand, and the night of the 23rd of June, when the whole town sets them off. The player can buy some and light them too.
use super::me::{Mode, Where};
use super::play::Spark;
use super::Game;
use super::act::Actor;
use crate::fest::Draw;
use crate::folk::On;
use crate::render::Halo;
use crate::sound::{Bus, Put};
use crate::t;
use crate::world::hash;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// The address, where the stall stands, and which way it looks: from the kerb to the houses. After the lists of the town hall and of El Nacional, beteve and Barcelona Secreta for the last few years; some move a little from one year to the next. Each was slid along its pavement to the nearest spot clear of trees, lamps, crossings and tram rails.
pub const STALLS: [(&str, [f32; 2], [f32; 2]); 30] = [
    ("Passeig de Lluís Companys, 23", [821.2, -458.5], [-0.97, -0.22]),
    ("Passeig de Sant Joan, 104", [-17.6, -1393.2], [0.71, -0.70]),
    ("Avinguda Diagonal, 284", [1152.0, -1715.8], [0.59, -0.81]),
    ("Carrer de Provença, 343", [-163.0, -1411.6], [0.44, -0.90]),
    ("Rambla del Carmel, 62", [-1014.4, -4127.9], [-0.99, 0.15]),
    ("Carrer de Porto, 29", [-1139.1, -4845.7], [-1.00, 0.09]),
    ("Ronda del Guinardó, 111", [223.5, -3161.4], [-0.71, -0.71]),
    ("Avinguda del Paral·lel, 49", [193.5, 1367.3], [-0.07, 1.00]),
    ("Gran Via de les Corts Catalanes, 361", [-1848.6, 1406.5], [-0.77, -0.64]),
    ("Avinguda Diagonal, 616", [-2428.7, -579.1], [-0.32, -0.95]),
    ("Plaça de Pius XII, 4", [-3928.7, 38.4], [0.44, 0.90]),
    ("Rambla de Badal, 75", [-3127.4, 1992.7], [-0.96, 0.29]),
    ("Rambla de Badal, 167", [-3319.8, 1290.8], [-0.91, 0.42]),
    ("Passeig dels Quinze, 40", [475.9, -4462.7], [0.93, -0.37]),
    ("Ronda del General Mitre, 55", [-3033.0, -986.0], [-0.84, 0.55]),
    ("Passeig de Sant Joan Bosco, 2", [-3438.6, -717.6], [0.71, -0.70]),
    ("Carrer Gran de la Sagrera, 15", [1783.3, -3437.5], [-1.00, 0.04]),
    ("Carrer Gran de la Sagrera, 58", [1779.9, -3858.4], [1.00, -0.04]),
    ("Travessera de Dalt, 125", [-882.6, -2838.0], [-0.63, -0.77]),
    ("Rambla de Prim, 92", [3601.9, -3258.0], [0.71, -0.71]),
    ("Avinguda Diagonal, 82", [3205.1, -2429.5], [-0.31, -0.95]),
    ("Avinguda Diagonal, 209", [1631.3, -1859.8], [0.32, 0.95]),
    ("Carrer del Pont del Treball Digne, 15", [2162.9, -3930.8], [-0.82, 0.58]),
    ("Carrer de la Selva de Mar, 169", [2591.5, -3094.5], [-0.71, 0.71]),
    ("Carrer de Bilbao, 31", [2932.7, -1626.7], [-0.69, 0.72]),
    ("Avinguda Meridiana, 54", [1428.6, -1229.0], [1.00, 0.00]),
    ("Avinguda Meridiana, 151", [1395.9, -2755.9], [-1.00, -0.03]),
    ("Carrer de Pere IV, 2", [1659.6, -671.3], [0.85, 0.53]),
    ("Carrer de Lope de Vega, 236", [2100.6, -2649.3], [0.69, -0.73]),
    ("Rambla del Poblenou, 160", [2015.9, -2190.9], [0.71, -0.70]),
];
pub fn open(m: i64, d: i64, h: f32) -> bool { m == 6 && (10..=23).contains(&d) && (10.0..22.0).contains(&h) }
/// Where its customers stand.
pub fn queue(k: usize) -> [f32; 2] { let (_, p, u) = STALLS[k]; [p[0] + u[0] * 2.9, p[1] + u[1] * 2.9] }

const BANG: u8 = 0; const STRING: u8 = 1; const FOUNTAIN: u8 = 2; const WHIRL: u8 = 3;
const GOLD: [f32; 3] = [1.0, 0.62, 0.16]; const SILVER: [f32; 3] = [0.9, 0.93, 1.0]; const COLOURS: [[f32; 3]; 5] = [GOLD, SILVER, [0.3, 1.0, 0.45], [1.0, 0.25, 0.2], [0.45, 0.55, 1.0]];
/// One that has been lit. t: since then, in seconds. next: when it goes off, or does the next thing.
struct Live { p: Vec3, v: Vec3, kind: u8, t: f32, next: f32, left: u32, way: f32, c: [f32; 3], own: bool }
#[derive(Default)] pub struct Petards { /** how many the player has */ pub stock: u32, mine: u32, lit: Vec<Live>, /** flashes: where, since when, how big */ flash: Vec<(Vec3, f32, f32)>, smoke: Vec<(Vec3, f32, f32)>, wait: [f32; 2], seed: i32 }
impl Petards { fn r(&mut self) -> f32 { self.seed = self.seed.wrapping_add(1); hash(self.seed, 733) } }

impl Game {
    /// How many go off round here in a second, near by and far off: all the night of Sant Joan, a few in the days before it, and some as the new year begins.
    fn banging(&self) -> [f32; 2] {
        let (_, m, d) = crate::clock::date(self.week.date); let h = self.week.h; let night = if h < 6.0 { h + 24.0 } else { h }; let wet = 1.0 - self.rain.min(0.8); match (m, d) {
            (6, 23) => { let k = match night { n if n < 12.0 => 0.02, n if n < 18.0 => 0.10, n if n < 21.0 => 0.30, n if n < 27.0 => 1.0, n if n < 29.0 => 0.35, _ => 0.05 }; [k * 2.0 * wet, k * 3.0 * wet] }
            (6, 10..=22) if (16.0..24.0).contains(&night) => { let k = (d - 8) as f32 / 14.0; [0.030 * k * wet, 0.07 * k * wet] } (6, 24) if (11.0..24.0).contains(&night) => [0.03 * wet, 0.06 * wet], (12, 31) if night >= 24.0 && night < 25.5 => [0.4 * wet, 1.4 * wet], _ => [0.0; 2] }
    }
    fn light_one(&mut self, p: Vec3, kind: u8, v: Vec3, own: bool) { let s = &mut self.petards; if s.lit.len() > 24 { return; } let (a, c) = (s.r() * TAU, s.r()); let fuse = if own { 1.9 } else { 0.5 + 1.2 * s.r() }; s.lit.push(Live { p, v, kind, t: 0.0, next: fuse, left: match kind { STRING => 12 + (c * 12.0) as u32, FOUNTAIN => 110, WHIRL => 46, _ => 1 }, way: a, c: COLOURS[(c * 4.99) as usize], own }); }
    pub fn petards_tick(&mut self, dt: f32) {
        if self.deep.is_some() || self.streets.low.under() { self.petards.lit.clear(); self.petards.flash.clear(); self.petards.smoke.clear(); return; } let at = self.at; let eye = self.cam.pos; let rate = self.banging();
        // those of the neighbours: near by one sees them, with somebody who lit them if there is anybody
        for k in 0..2 { self.petards.wait[k] -= dt; if rate[k] <= 0.0 { self.petards.wait[k] = self.petards.wait[k].max(0.5); continue; } if self.petards.wait[k] > 0.0 { continue; } let (a, b, c, d) = { let s = &mut self.petards; (s.r(), s.r(), s.r(), s.r()) }; self.petards.wait[k] = (0.25 + 1.5 * a) / rate[k]; let way = b * TAU;
            if k == 1 { let far = 160.0 + 900.0 * c * c; let p = Vec3::new(at[0] + way.cos() * far, eye.y.min(self.land.open(at[0], at[1]) + 20.0), at[1] + way.sin() * far); for j in 0..if d < 0.25 { 9 } else { 1 } { self.crack(p, 0.9, j as f32 * 0.085); } continue; }
            let far = 9.0 + 75.0 * c * c; let mut p = [at[0] + way.cos() * far, at[1] + way.sin() * far]; if let Some(i) = self.folk.all.iter().position(|q| q.on == On::Street && !q.held && q.event == 0 && q.legs.is_empty() && (q.x - p[0]).hypot(q.z - p[1]) < 14.0) { let q = &self.folk.all[i]; p = [q.x + 2.6 * way.sin(), q.z + 2.6 * way.cos()]; }
            if !matches!(self.streets.surface(p[0], p[1]), 0..=4) || (p[0] - at[0]).hypot(p[1] - at[1]) < 5.0 { self.petards.wait[k] = 0.05; continue; } let y = self.floor(p[0], p[1]); let kind = if d < 0.52 { BANG } else if d < 0.72 { STRING } else if d < 0.90 { FOUNTAIN } else { WHIRL }; self.light_one(Vec3::new(p[0], y + 0.03, p[1]), kind, Vec3::ZERO, false); }
        let mut l = std::mem::take(&mut self.petards.lit); l.retain_mut(|q| {
            q.t += dt; q.p += q.v * dt; let y = self.floor(q.p.x, q.p.z) + 0.03; if q.p.y <= y { q.p.y = y; q.v = if q.v.length() > 0.8 { Vec3::new(q.v.x * 0.45, -q.v.y * 0.3, q.v.z * 0.45) } else { Vec3::ZERO }; } else { q.v.y -= 9.8 * dt; }
            if q.t < q.next { let r = self.petards.r(); if r < dt * 40.0 { self.spark(q.p + Vec3::Y * 0.06, Vec3::new(r * 20.0 - 0.4, 0.9, 0.4 - r * 17.0), GOLD, 0.16, 0.018, 3.0); } return true; } q.left -= 1;
            match q.kind {
                BANG => { self.bang(q.p, 1.0, q.own); false }
                // a string of them along the ground, the last one the biggest
                STRING => { q.p.x += q.way.cos() * 0.16; q.p.z += q.way.sin() * 0.16; q.next = q.t + 0.075 + 0.03 * self.petards.r(); self.bang(q.p, if q.left == 0 { 1.3 } else { 0.55 }, q.own); q.left > 0 }
                FOUNTAIN => { q.next = q.t + 0.045; let high = (q.left as f32 / 30.0).min(1.0) * (1.0 + 0.25 * (q.t * 7.0).sin()); for _ in 0..(7.0 * (dt / 0.045).clamp(1.0, 4.0)) as i32 { let (a, b, c) = { let s = &mut self.petards; (s.r() * TAU, s.r(), s.r()) }; self.spark(q.p + Vec3::Y * 0.18, Vec3::new(a.cos() * b * 1.1, (4.6 + 1.6 * c) * high, a.sin() * b * 1.1), if c < 0.35 { q.c } else { GOLD }, 0.55 + 0.35 * b, 0.012 + 0.006 * c, 7.5); } if q.left % 12 == 5 { self.fizz(q.p, 0.5); self.petards.smoke.push((q.p + Vec3::Y * 1.3, 0.0, 0.8)); } q.left > 0 }
                // one that spins and runs about, and ends with a bang
                _ => { q.next = q.t + 0.04; q.way += 1.1; let w = q.way * 0.13; q.p.x += w.cos() * 0.09; q.p.z += w.sin() * 0.09; for s in [0.0, PI] { let a = q.way + s; self.spark(q.p + Vec3::Y * 0.08, Vec3::new(a.cos() * 3.2, 0.8, a.sin() * 3.2), q.c, 0.30, 0.014, 5.0); } if q.left % 12 == 5 { self.fizz(q.p, 0.6); } if q.left == 0 { self.bang(q.p, 1.0, q.own); } q.left > 0 }
            } }); l.append(&mut self.petards.lit); self.petards.lit = l;
        let s = &mut self.petards; s.flash.retain_mut(|f| { f.1 += dt; f.1 < 0.14 }); s.smoke.retain_mut(|f| { f.1 += dt; f.0 += Vec3::new(0.32, 0.26, 0.18) * dt; f.1 < 4.5 }); if s.smoke.len() > 40 { let n = s.smoke.len() - 40; s.smoke.drain(..n); }
    }
    fn spark(&mut self, p: Vec3, v: Vec3, c: [f32; 3], left: f32, size: f32, fall: f32) { if self.fun.sparks.len() < 850 { self.fun.sparks.push(Spark { p, v, c, glow: true, left, size, fall }); } }
    /// What one hears of a bang: a crack near by, a thud from the next street.
    fn crack(&mut self, p: Vec3, big: f32, late: f32) { let far = p.distance(self.cam.pos); let r = self.petards.r(); if let Some(s) = &mut self.sound { let (_, q) = self.ears.from(p.x, p.z, 30.0, 1400.0); s.shot("bang", Put { gain: (1.2 * big / (1.0 + far / 24.0)).min(0.95), low: (16000.0 * (-far / 190.0).exp()).max(650.0), send: 0.35 + (far / 400.0).min(0.35), ..q }.rate((0.85 + 0.35 * r) / big.sqrt()), late + far / 343.0, Bus::Town); } }
    fn fizz(&mut self, p: Vec3, k: f32) { let far = p.distance(self.cam.pos); if let Some(s) = &mut self.sound { let (_, q) = self.ears.from(p.x, p.z, 4.0, 70.0); s.shot("fizz", Put { gain: k / (1.0 + far / 7.0), ..q }, far / 343.0, Bus::Town); } }
    fn bang(&mut self, p: Vec3, big: f32, own: bool) {
        self.crack(p, big, 0.0); self.petards.flash.push((p + Vec3::Y * 0.1, 0.0, big)); if big > 0.9 || self.petards.r() < 0.25 { self.petards.smoke.push((p + Vec3::Y * 0.25, 0.0, big)); } for _ in 0..(9.0 * big) as i32 { let (a, b, c) = { let s = &mut self.petards; (s.r() * TAU, s.r(), s.r()) }; self.spark(p + Vec3::Y * 0.08, Vec3::new(a.cos() * (1.0 + 4.0 * b), 1.0 + 3.5 * c, a.sin() * (1.0 + 4.0 * b)), if c < 0.5 { SILVER } else { GOLD }, 0.12 + 0.2 * b, 0.016, 6.0); }
        // whoever stands close jumps; pigeons do not wait for the second one
        for q in &mut self.folk.all { let d = (q.x - p.x).hypot(q.z - p.z); if q.on == On::Street && !q.held && d < if own { 5.0 } else { 2.2 } * big && hash(q.id as i32, 31) < 0.5 { q.scare = q.scare.max(0.9 + hash(q.id as i32, 32)); } } self.petards.seed ^= (p.x * 31.0) as i32;
    }
    /// Where something has just gone off, for what has wings.
    pub fn bangs(&self) -> impl Iterator<Item = ([f32; 2], f32)> + '_ { self.petards.flash.iter().map(|f| ([f.0.x, f.0.z], 24.0 * f.2)) }
    pub fn petard_here(&self, x: f32, z: f32) -> Option<f32> { let (_, m, d) = crate::clock::date(self.week.date); if !open(m, d, self.week.h) { return None; } (0..STALLS.len()).map(|k| { let (_, p, u) = STALLS[k]; (p[0] + u[0] * 1.6 - x).hypot(p[1] + u[1] * 1.6 - z) }).filter(|d| *d < 3.4).min_by(|a, b| a.total_cmp(b)) }
    pub fn buy_petards(&mut self) { self.petards.stock += 10; self.act.own.gest = Some(("talk", 0.0, 1.6)); self.hear("ding", 0.6); let r = self.petards.r(); let b = if r < 0.34 { t!("Bangers, a string, fountains and a drunken one. Light it on the ground and step back.") } else if r < 0.67 { t!("“For the 23rd, eh? Not under anybody’s balcony.”") } else { t!("“And these for the little one: they only crackle.”") }; self.say(t!("A bag of ten firecrackers"), b, 6.0); }
    /// For scripted pictures: one of a kind, so many metres ahead.
    pub fn try_petard(&mut self, kind: u8, far: f32) { let (x, z) = (self.me.x + self.me.yaw.sin() * far, self.me.z - self.me.yaw.cos() * far); let y = self.floor(x, z) + 0.03; self.light_one(Vec3::new(x, y, z), kind, Vec3::ZERO, true); }
    /// Lights one and throws it a little way ahead.
    pub fn light_petard(&mut self) { if self.petards.stock == 0 || self.mode != Mode::Foot || self.me.on != Where::Street { return; } let n = self.petards.stock; self.petards.stock -= 1; self.act.own.gest = Some(("shove", 0.0, 1.0)); let f = Vec3::new(self.me.yaw.sin(), 0.0, -self.me.yaw.cos()); let p = Vec3::new(self.me.x, self.floor(self.me.x, self.me.z) + 1.1, self.me.z) + f * 0.5; self.light_one(p, [BANG, STRING, FOUNTAIN, BANG, WHIRL][n as usize % 5], f * 4.2 + Vec3::Y * 1.2, true); self.petards.mine += 1;
        let (_, m, d) = crate::clock::date(self.week.date); let h = self.week.h; if m == 6 && d == 23 && !(6.0..20.5).contains(&h) { if self.petards.mine >= 6 { self.done("petards"); } } else { self.petards.mine = 0; } }

    // ---------- the picture
    pub fn petard_halos(&self, eye: Vec3, halos: &mut Vec<Halo>) { for (p, t, big) in &self.petards.flash { let k = (1.0 - t / 0.14).powi(2) * 2.2; halos.push(Halo { at: (*p - eye).to_array(), size: 1.5 * big + 0.5, col: [k, k * 0.90, k * 0.72], soft: 1.0 }); } let lit = 0.016 + 0.05 * (1.0 - self.light.night); for (p, t, big) in &self.petards.smoke { let far = p.distance(eye); let k = lit * (t * 5.0).min(1.0) * (1.0 - t / 4.5).powi(2) * ((far - 0.8) / 2.0).clamp(0.0, 1.0); halos.push(Halo { at: (*p - eye).to_array(), size: 0.35 + 0.55 * big * t.sqrt(), col: [k; 3], soft: 0.0 }); } }
    pub fn petard_lamps(&self, eye: Vec3, out: &mut Vec<(f32, [f32; 3])>) { for (p, t, _) in &self.petards.flash { if *t < 0.07 && p.distance(eye) < 60.0 { out.push((0.0, (*p + Vec3::Y * 0.9).to_array())); } } for q in self.petards.lit.iter().filter(|q| q.kind == FOUNTAIN && q.t >= q.next - 0.1 && q.left < 110) { if q.p.distance(eye) < 60.0 { out.push((1.0, (q.p + Vec3::Y * 1.3).to_array())); } } }
    pub fn draw_petards(&self, d: &mut Draw) {
        for q in &self.petards.lit { if q.p.distance(self.cam.pos) > 40.0 { continue; } let a = q.way; d.tube(q.p, q.p + if q.kind == FOUNTAIN { Vec3::Y * 0.18 } else { Vec3::new(a.cos() * 0.07, 0.01, a.sin() * 0.07) }, if q.kind == FOUNTAIN { 0.035 } else { 0.011 }, if q.kind == FOUNTAIN { 0.030 } else { 0.011 }, 0, [0.62, 0.03, 0.03]); }
        let (_, m, day) = crate::clock::date(self.clock.today()); if m != 6 || !(9..=24).contains(&day) { return; } let now = open(m, day, self.week.h); let e = self.cam.pos; for (k, (_, p, u)) in STALLS.iter().enumerate() { if (p[0] - e.x).hypot(p[1] - e.z) < 130.0 { stall(d, Vec3::new(p[0], self.floor(p[0], p[1]), p[1]), *u, k, now); } }
    }
    pub fn petard_sellers(&self, l: &mut Vec<Actor>) { let (_, m, d) = crate::clock::date(self.week.date); if !open(m, d, self.week.h) { return; } let e = self.cam.pos; for (k, (_, p, u)) in STALLS.iter().enumerate() { if (p[0] - e.x).hypot(p[1] - e.z) > 60.0 { continue; } let at = Vec3::new(p[0] - u[0] * 0.15, self.floor(p[0], p[1]) + 0.08, p[1] - u[1] * 0.15); l.push(self.somebody(170 + k as u32, d as i32 * 7 + k as i32 * 131, at, u[0].atan2(-u[1]), 0.0, 0.0, Some("talk"))); } }
}

/// Letters as strokes, one high: what the sign says.
const SIGN: [(&[[[f32; 2]; 2]], f32); 7] = {
    const P: &[[[f32; 2]; 2]] = &[[[0.0, 0.0], [0.0, 1.0]], [[0.0, 1.0], [0.5, 0.95]], [[0.5, 0.95], [0.5, 0.5]], [[0.5, 0.5], [0.0, 0.45]]]; const E: &[[[f32; 2]; 2]] = &[[[0.0, 0.0], [0.0, 1.0]], [[0.0, 1.0], [0.5, 1.0]], [[0.0, 0.5], [0.4, 0.5]], [[0.0, 0.0], [0.5, 0.0]]]; const T: &[[[f32; 2]; 2]] = &[[[0.3, 0.0], [0.3, 1.0]], [[0.0, 1.0], [0.6, 1.0]]]; const A: &[[[f32; 2]; 2]] = &[[[0.0, 0.0], [0.3, 1.0]], [[0.3, 1.0], [0.6, 0.0]], [[0.12, 0.36], [0.48, 0.36]]]; const R: &[[[f32; 2]; 2]] = &[[[0.0, 0.0], [0.0, 1.0]], [[0.0, 1.0], [0.5, 0.95]], [[0.5, 0.95], [0.5, 0.5]], [[0.5, 0.5], [0.0, 0.45]], [[0.15, 0.47], [0.55, 0.0]]]; const D: &[[[f32; 2]; 2]] = &[[[0.0, 0.0], [0.0, 1.0]], [[0.0, 1.0], [0.38, 0.95]], [[0.38, 0.95], [0.56, 0.5]], [[0.56, 0.5], [0.38, 0.05]], [[0.38, 0.05], [0.0, 0.0]]]; const S: &[[[f32; 2]; 2]] = &[[[0.52, 0.9], [0.1, 1.0]], [[0.1, 1.0], [0.0, 0.72]], [[0.0, 0.72], [0.5, 0.35]], [[0.5, 0.35], [0.42, 0.0]], [[0.42, 0.0], [0.0, 0.1]]];
    [(P, 0.5), (E, 0.5), (T, 0.6), (A, 0.6), (R, 0.55), (D, 0.56), (S, 0.52)] };
/// A kiosk of sheet metal: shelves of boxes behind a counter, or its shutter down.
fn stall(d: &mut Draw, c: Vec3, u: [f32; 2], k: usize, now: bool) {
    let (f, r) = (Vec3::new(u[0], 0.0, u[1]), Vec3::new(-u[1], 0.0, u[0])); let at = |x: f32, y: f32, z: f32| c + r * x + Vec3::Y * y + f * z; let q = Quat::from_rotation_y((-r.z).atan2(r.x)); let paint = [[0.62, 0.03, 0.03], [0.75, 0.42, 0.02], [0.04, 0.12, 0.42]][k % 3]; let pale = [0.72, 0.70, 0.64]; let white = [0.80, 0.78, 0.72]; let (w, deep) = (1.65, 0.85);
    d.block(at(0.0, 0.05, 0.0), q, [w, 0.05, deep], 0, [0.16; 3]); d.block(at(0.0, 1.25, -deep), q, [w, 1.20, 0.03], 0, pale); for s in [-1.0f32, 1.0] { d.block(at(s * w, 1.25, 0.0), q, [0.03, 1.20, deep], 0, pale); d.block(at(s * (w + 0.032), 1.25, 0.0), q, [0.004, 0.40, deep * 0.9], 0, paint); } d.block(at(0.0, 2.48, 0.0), q, [w + 0.10, 0.04, deep + 0.10], 0, paint); d.block(at(0.0, 0.50, deep), q, [w, 0.45, 0.03], 0, paint);
    // the sign, on both sides
    for s in [1.0f32, -1.0] { let z = s * (deep + 0.06); d.block(at(0.0, 2.72, z), q, [w, 0.26, 0.03], 0, paint); let tall = 0.34; let text = [0usize, 1, 2, 3, 4, 5, 6]; let long: f32 = text.iter().map(|j| SIGN[*j].1 + 0.2).sum::<f32>() - 0.2; let mut x = -long * tall * 0.5; for j in text { let (l, wide) = SIGN[j]; for [a, b] in l { let p = |p: [f32; 2]| at(-s * (x + p[0] * tall), 2.55 + p[1] * tall, z + s * 0.045); let (a, b) = (p(*a), p(*b)); let way = b - a; let m = (a + b) * 0.5; let side = f * s; let up = way.normalize_or(Vec3::Y); let turn = Quat::from_mat3(&glam::Mat3::from_cols(up.cross(side), up, side)); d.block(m, turn, [0.026, way.length() * 0.5 + 0.018, 0.008], if now { 6 } else { 0 }, if now { white.map(|c| c * 0.8) } else { white }); } x += (wide + 0.2) * tall; } }
    if !now { for j in 0..14 { d.block(at(0.0, 1.00 + 0.1 * j as f32, deep - 0.02), q, [w - 0.02, 0.046, 0.02], 3, [0.42, 0.43, 0.45]); } return; }
    d.block(at(0.0, 0.97, deep + 0.10), q, [w, 0.02, 0.22], 0, [0.45, 0.32, 0.18]); for j in 0..11 { d.block(at(-w + 0.15 + 0.3 * j as f32, 2.36, deep + 0.34), q * Quat::from_rotation_x(-0.35), [0.15, 0.012, 0.32], 0, if j % 2 == 0 { paint } else { white }); } d.block(at(0.0, 2.40, 0.1), q, [1.2, 0.02, 0.05], 6, [0.9, 0.86, 0.74]);
    // boxes on the shelves, and bags, rockets and strings on the counter
    const BOX: [[f32; 3]; 8] = [[0.75, 0.04, 0.04], [0.90, 0.55, 0.03], [0.04, 0.22, 0.60], [0.05, 0.42, 0.14], [0.55, 0.05, 0.38], [0.85, 0.80, 0.70], [0.90, 0.24, 0.02], [0.02, 0.40, 0.45]];
    for row in 0..4 { let y = 0.98 + 0.36 * row as f32; d.block(at(0.0, y - 0.015, -deep + 0.20), q, [w - 0.04, 0.012, 0.18], 0, [0.35, 0.35, 0.36]); let mut x = -w + 0.10; let mut j = 0; while x < w - 0.34 { let h = |n| hash(k as i32 * 977 + row * 131 + j, n); let (a, b) = (0.05 + 0.08 * h(1), 0.07 + 0.07 * h(2)); d.block(at(x + a, y + b, -deep + 0.20), q, [a, b, 0.10], 0, BOX[(h(3) * 7.99) as usize]); d.block(at(x + a, y + b, -deep + 0.303), q, [a * 0.55, b * 0.35, 0.003], 0, BOX[(h(4) * 7.99) as usize]); x += a * 2.0 + 0.015; j += 1; } }
    for j in 0..9 { let h = |n| hash(k as i32 * 53 + j, n); let x = -1.45 + 0.20 * j as f32; d.block(at(x, 1.03, deep + 0.10), q * Quat::from_rotation_y(h(5) - 0.5), [0.07, 0.045, 0.05], 0, BOX[(h(6) * 7.99) as usize]); } for j in 0..7 { let x = 0.75 + 0.09 * j as f32; let p = at(x, 0.99, deep + 0.06); d.tube(p, p + Vec3::Y * 0.62 - f * 0.06, 0.005, 0.005, 0, [0.5, 0.38, 0.2]); d.tube(p + Vec3::Y * 0.40, p + Vec3::Y * 0.64 - f * 0.05, 0.022, 0.022, 0, BOX[j % 8]); d.tube(p + Vec3::Y * 0.64 - f * 0.05, p + Vec3::Y * 0.71 - f * 0.055, 0.024, 0.002, 0, BOX[(j + 3) % 8]); }
}
