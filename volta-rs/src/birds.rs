// The other birds of the city: flocks that cross the sky now and then, each at its season and its hour, and small ones in the trees and on the eaves. A part of the game (game.rs) of its own; what they look like is in alive.rs.
use super::*;
use crate::world::hash;
use std::f32::consts::TAU;

/// Kinds, as they stand in alive::FOWLS.
pub const PARAKEET: usize = 2; pub const STARLING: usize = 3; pub const CORMORANT: usize = 4; pub const STORK: usize = 5; pub const FALCON: usize = 6; pub const SPARROW: usize = 7; pub const BLACKBIRD: usize = 8; pub const MAGPIE: usize = 9; pub const DOVE: usize = 10; pub const FLAMINGO: usize = 11;
/// How a flock flies: in a V, as one cloud, or round and round on warm air.
#[derive(Clone, Copy, PartialEq)] enum Way { V, Cloud, Round, Swarm }
struct Flock { kind: usize, way: Way, n: i32, from: Vec3, to: Vec3, t: f32, long: f32, seed: i32 }
/// One that sits somewhere, or is on its way to sit somewhere else.
struct Sitter { kind: usize, p: Vec3, yaw: f32, wait: f32, beat: f32, to: Option<(Vec3, Vec3, f32)>, low: bool }
#[derive(Default)] pub struct Birds { flock: Option<Flock>, wait: f32, sit: Vec<Sitter>, look: f32, n: i32 }

impl Flock {
    fn at(&self, k: i32, t: f32) -> Vec3 {
        let h = |j| hash(k + self.seed * 31, j); let u = t - self.t; let side = Vec3::new(-self.to.z, 0.0, self.to.x);
        match self.way {
            Way::V => { let row = ((k + 1) / 2) as f32; let s = if k % 2 == 0 { 1.0 } else { -1.0 }; let gap = if self.kind == FLAMINGO { 2.1 } else { 1.5 }; self.from + self.to * (13.5 * u - row * gap + (t * 0.5 + h(1) * 6.0).sin() * 0.25) + side * (s * row * gap * 0.75 + (t * 0.37 + h(2) * 6.0).sin() * 0.3) + Vec3::Y * ((t * 0.6 + h(3) * 6.0).sin() * 0.35 + (u * 0.21).sin() * 3.0) }
            Way::Cloud => { let c = self.from + self.to * (13.0 * u) + side * (u * 0.33).sin() * 26.0 + Vec3::Y * (u * 0.45).sin() * 5.0; c + Vec3::new((h(1) - 0.5) * 13.0 + (t * 0.9 + h(4) * 6.0).sin(), (h(2) - 0.5) * 5.0 + (t * 1.1 + h(5) * 6.0).sin() * 0.6, (h(3) - 0.5) * 13.0 + (t * 0.8 + h(6) * 6.0).cos()) }
            Way::Round => { let r = 15.0 + 24.0 * h(1); let a = t * 9.5 / r + h(2) * TAU; self.from + self.to * (u * 1.6) + Vec3::new(a.cos() * r, u * 0.55 + h(3) * 26.0 + (a * 2.0).sin(), a.sin() * r) }
            // starlings: every one keeps to its place in a cloud that is pulled and folded by slow waves
            Way::Swarm => { let g = h(1) * TAU; let y = h(2) * 2.0 - 1.0; let r = h(3).cbrt(); let c = (1.0 - y * y).sqrt() * r; let q = Vec3::new(g.cos() * c, y * r, g.sin() * c); let w = |a: f32, b: f32| (u * a + b + q.x * 2.3 + q.z * 1.7).sin(); let big = 1.0 + 0.35 * (u * 0.31).sin(); let p = Vec3::new(q.x * 34.0 * big + w(0.9, 0.0) * 12.0, q.y * 13.0 / big + w(1.1, 2.0) * 9.0, q.z * 22.0 + w(0.7, 4.0) * 13.0); let a = u * 0.055; let s = Vec3::new((a * 3.1).sin() * 60.0, (u * 0.23).sin() * 14.0, (a * 4.3).cos() * 50.0); self.from + s + p + Vec3::new((t * 2.0 + h(4) * 6.0).sin(), (t * 2.3 + h(5) * 6.0).cos(), 0.0) * 0.4 }
        }
    }
}

impl Game {
    /// The same, already half way: to look at.
    pub fn flock_now(&mut self, kind: usize) { self.send_flock(kind); if let Some(f) = self.birds.flock.as_mut().filter(|f| matches!(f.way, Way::V | Way::Cloud)) { f.t -= f.long * 0.42; } }
    /// A flock of a kind, on its way past the player.
    pub fn send_flock(&mut self, kind: usize) {
        let b = &mut self.birds; b.n += 1; let seed = b.n; let r = |j| hash(seed, 610 + j); let (way, n, long, up) = match kind { STARLING => (Way::Swarm, 210, 75.0, 62.0), STORK => (Way::Round, 5 + (r(1) * 11.0) as i32, 80.0, 70.0), FALCON => (Way::Round, 1, 60.0, 42.0), CORMORANT => (Way::V, 9 + (r(1) * 14.0) as i32, 36.0, 48.0), FLAMINGO => (Way::V, 7 + (r(1) * 9.0) as i32, 36.0, 55.0), DOVE => (Way::Cloud, 5 + (r(1) * 6.0) as i32, 22.0, 20.0), _ => (Way::Cloud, 22 + (r(1) * 26.0) as i32, 34.0, 30.0) };
        // they come in where the player can see them
        let [x, z] = self.at; let ground = self.land.open(x, z).max(self.top_at(x, z) - 8.0); let y = ground + up * (0.8 + 0.5 * r(2)); let y = if self.mode == Mode::Fly { (self.bird.p.y - 4.0 + 20.0 * r(3)).max(ground + 16.0) } else { y }; let g = self.cam.yaw + (r(4) - 0.5) * 1.2; let ahead = Vec3::new(g.sin(), 0.0, -g.cos()); let a = r(5) * TAU; let to = Vec3::new(a.cos(), 0.0, a.sin()); let c = Vec3::new(x, y, z) + ahead * (32.0 + 40.0 * r(6));
        let from = match way { Way::V | Way::Cloud => c - to * 13.0 * long * 0.45, _ => c + ahead * if way == Way::Swarm { 60.0 } else { 14.0 } }; self.birds.flock = Some(Flock { kind, way, n, from, to, t: self.time as f32, long, seed });
    }
    /// Where a small bird could sit near by: in a tree, on the edge of a roof, or on the pavement.
    fn seat_for(&self, kind: usize, seed: i32) -> Option<(Vec3, bool)> {
        let r = |j| hash(seed, 700 + j); let eye = self.cam.pos; let (a, d) = (r(0) * TAU, 9.0 + 42.0 * r(1).sqrt()); let (x, z) = (self.at[0] + a.cos() * d, self.at[1] + a.sin() * d);
        if r(2) < match kind { SPARROW => 0.45, DOVE => 0.2, MAGPIE | BLACKBIRD => 0.25, _ => 0.0 } { return (matches!(self.streets.surface(x, z), 1..=3) && !self.folk.all.iter().any(|p| (p.x - x).hypot(p.z - z) < 4.0)).then(|| (Vec3::new(x, self.floor(x, z), z), true)); }
        if r(2) > 0.80 && kind != BLACKBIRD { let l = self.roofs.get(&((x / 8.0).floor() as i32, (z / 8.0).floor() as i32))?; let (y, o, _) = l.iter().max_by(|a, b| a.0.total_cmp(&b.0))?; if o.len() < 3 || *y > eye.y + 40.0 { return None; } let k = (r(3) * o.len() as f32) as usize % o.len(); let (p, q) = (o[k], o[(k + 1) % o.len()]); let u = r(4); let p = [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]; return ((p[0] - x).hypot(p[1] - z) < 40.0).then(|| (Vec3::new(p[0], y + 0.02, p[1]), false)); }
        let l = self.cells.get(&(cell_of(x), cell_of(z)))?; let near = l.puts.iter().filter(|q| self.wild_trees.contains(&q.model)).min_by(|a, b| { let d = |q: &cell::Put| (q.inst.pos[0] - x).hypot(q.inst.pos[2] - z); d(a).total_cmp(&d(b)) })?; let o = &self.lods[near.model as usize]; let q = near.inst; if (q.pos[0] - x).hypot(q.pos[2] - z) > 14.0 || o.h * q.sy < 3.5 { return None; }
        let (g, k) = (r(5) * TAU, 0.72 + 0.24 * r(6)); let rad = o.r * q.sx * k.min(0.95) * (0.55 + 0.3 * r(7)); Some((Vec3::new(q.pos[0] + g.cos() * rad, q.pos[1] + o.h * q.sy * k, q.pos[2] + g.sin() * rad), false))
    }
    pub fn birds_tick(&mut self, dt: f32) {
        let t = self.time as f32; let h = self.week.h; let (_, month, _) = crate::clock::date(self.clock.today()); let sunset = self.clock.sunset(); let day = (6.8..sunset + 0.2).contains(&h); let open = self.deep.is_none() && !self.streets.low.under() && self.film.is_none(); let at = self.at;
        if self.birds.flock.as_ref().is_some_and(|f| t - f.t > f.long || !open) { self.birds.flock = None; self.birds.wait = 14.0 + 40.0 * hash(self.birds.n, 5); } self.birds.wait -= dt;
        if self.birds.flock.is_none() && self.birds.wait < 0.0 && open && day && self.rain < 0.25 { let r = hash(self.birds.n, 606); let dusk = h > sunset - 1.3; let winter = matches!(month, 10..=12 | 1..=3); let kind = if dusk && winter && r < 0.75 { STARLING } else if matches!(month, 2..=8) && (10.0..18.0).contains(&h) && r < 0.2 { STORK } else if r < 0.36 { FALCON } else if r < 0.58 && matches!(month, 9..=12 | 1..=4) { CORMORANT } else if r > 0.94 { FLAMINGO } else if r > 0.74 { DOVE } else { 0 }; self.send_flock(if kind == 0 { 99 } else { kind }); }
        // the small ones
        let mut l = std::mem::take(&mut self.birds.sit); let most = if !open || !day { 0 } else if self.rain > 0.25 { 4 } else { 20 }; let bird = self.mode == Mode::Fly; let pace = match self.mode { Mode::Foot => self.me.v.abs(), Mode::Ride => self.bike.v.abs(), Mode::Drive => self.car.v.abs(), _ => 0.0 };
        self.birds.look -= dt; if self.birds.look < 0.0 { self.birds.look = 0.25; if l.len() < most { self.birds.n += 1; let n = self.birds.n; let kind = match (hash(n, 81) * 10.0) as i32 { 0..=4 => SPARROW, 5 | 6 => BLACKBIRD, 7 => MAGPIE, 8 => DOVE, _ => PARAKEET }; if let Some((p, low)) = self.seat_for(kind, n) { let many = if kind == SPARROW { 3 } else if kind == PARAKEET { 2 } else { 1 }; for k in 0..many { let q = Vec3::new(hash(n, 90 + k) - 0.5, 0.0, hash(n, 95 + k) - 0.5) * if low { 1.8 } else { 0.7 }; l.push(Sitter { kind, p: if k == 0 { p } else if low { p + q } else { p + q + Vec3::Y * (hash(n, 99 + k) - 0.5) * 0.4 }, yaw: hash(n, 85 + k) * TAU, wait: 4.0 + 26.0 * hash(n, 88 + k), beat: hash(n, 83 + k) * 9.0, to: None, low }); } } } }
        let feet: Vec<[f32; 2]> = self.folk.all.iter().filter(|p| p.on == On::Street && (p.x - at[0]).abs() < 60.0 && (p.z - at[1]).abs() < 60.0).map(|p| [p.x, p.z]).collect(); let mut n = self.birds.n;
        for b in &mut l { b.wait -= dt; if let Some((a, c, u)) = &mut b.to { let d = a.distance(*c).max(1.0); *u += dt * 7.5 / d; let k = u.min(1.0); let e = k * k * (3.0 - 2.0 * k); let way = *c - *a; b.p = *a + way * e + Vec3::Y * ((k * std::f32::consts::PI).sin() * (0.8 + d * 0.10) + (t * 5.0 + b.beat).sin() * 0.12); b.yaw = way.x.atan2(-way.z); b.beat += dt * 9.0; if *u >= 1.0 { b.p = *c; b.to = None; b.wait = 5.0 + 25.0 * hash(n, 3); } continue; }
            let scared = b.low && (!bird && (at[0] - b.p.x).hypot(at[1] - b.p.z) < 2.2 + pace * 0.8 || feet.iter().any(|q| (q[0] - b.p.x).hypot(q[1] - b.p.z) < 1.5)); if b.low && b.wait.fract() < dt { let f = Vec3::new(b.yaw.sin(), 0.0, -b.yaw.cos()) * 0.16; if matches!(self.streets.surface(b.p.x + f.x, b.p.z + f.z), 1..=3) { b.p += f; } b.yaw += (b.beat * 7.7 + b.wait).sin(); }
            if scared || b.wait < 0.0 { n += 1; let mut to = None; for k in 0..6 { if let Some(q) = self.seat_for(b.kind, n * 7 + k).filter(|q| q.0.distance(b.p) < 60.0 && !(scared && q.1)) { to = Some(q); break; } } match to { Some((q, low)) => { b.low = low; b.to = Some((b.p, q, 0.0)); } None if scared => { b.to = Some((b.p, b.p + Vec3::new((b.beat).sin() * 40.0, 24.0, (b.beat).cos() * 40.0), 0.0)); b.low = false; } None => b.wait = 6.0 } } }
        self.birds.n = n; l.retain(|b| (b.p.x - at[0]).hypot(b.p.z - at[1]) < 75.0 && most > 0); self.birds.sit = l;
    }
    pub fn bird_near(&self, low: &str) -> Option<Vec3> { let at = self.at; self.birds.sit.iter().filter(|b| b.to.is_none() && b.low == (low == "low")).map(|b| b.p).min_by(|a, b| (a.x - at[0]).hypot(a.z - at[1]).total_cmp(&(b.x - at[0]).hypot(b.z - at[1]))) }
    pub fn draw_birds(&self, view: &View, crowd: &mut Crowd, eye: Vec3) {
        let t = self.time as f32; let still = rgba([1.0; 3], 0.0); let shapes = &self.alive.shapes; let mut put = |m: usize, p: Vec3, yaw: f32, pitch: f32, s: f32, shade: f32| { let d = p - eye; if view.ball(d, 1.2) { crowd.seen[0][m].push(Inst { pos: p.to_array(), yaw, sx: s, sy: s, tint: still, phase: 10.0 + pitch }); if d.length() < shade { crowd.seen[1][m].push(Inst { pos: p.to_array(), yaw, sx: s, sy: s, tint: still, phase: 10.0 + pitch }); } } };
        const B: usize = super::alive::BEATS; if let Some(f) = &self.birds.flock { let kind = if f.kind > FLAMINGO { DOVE } else { f.kind }; let grey = f.kind > FLAMINGO; for k in 0..f.n { let (p, q) = (f.at(k, t), f.at(k, t + 0.08)); let v = q - p; let h = hash(k, f.seed); let glide = match kind { STORK | FALCON => (t * 0.11 + h).fract() < 0.86, CORMORANT | FLAMINGO => false, _ => (t * 0.6 + h * 7.0).fract() < 0.2 }; let rate = match kind { STORK => 2.0, FLAMINGO => 3.2, CORMORANT => 4.2, FALCON => 4.0, STARLING => 10.0, _ => 6.5 }; let beat = if glide { 0 } else { ((t * rate + h * 5.0).fract() * B as f32) as usize % B }; let far = p.distance(eye); let s = if kind == STARLING { 1.15 + (far / 160.0).min(1.0) } else { 1.0 + (far / 260.0).min(0.7) }; let (yaw, pitch) = (v.x.atan2(-v.z), (v.y / v.x.hypot(v.z).max(0.01)).clamp(-0.7, 0.7)); if grey { put(self.bird_mesh[((t * 6.0 + h * 8.0).fract() * 8.0) as usize % 8], p, yaw, pitch, s, 0.0); } else { put(shapes.fowls[kind * B + beat], p, yaw, pitch, s, 0.0); } } }
        for b in &self.birds.sit { if b.p.distance(eye) > 80.0 { continue; } if b.to.is_some() { let m = if matches!(b.kind, SPARROW | BLACKBIRD) && (b.beat * 0.23).fract() < 0.3 { 0 } else { (b.beat.fract() * B as f32) as usize % B }; put(shapes.fowls[b.kind * B + m], b.p, b.yaw, 0.0, 1.0, 30.0); } else { put(shapes.sits[b.kind], b.p, b.yaw + ((t * 0.7 + b.beat).sin() * 1.4).round() * 0.35, if b.low && (t * 0.9 + b.beat).fract() < 0.3 { -0.5 } else { 0.0 }, 1.0, 30.0); } }
    }
}
