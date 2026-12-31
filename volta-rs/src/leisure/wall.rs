// The climbers of Barcelona have had the road tunnel of la Foixarda, on Montjuïc, to themselves since the traffic left it: here the whole length of its wall is one traverse, a step above the ground.
use super::*;

/// The wall, on the south-western side: where it begins, which way it runs, which way it lies from the road, and its length. From road 693 of data/below.json, 7 m wide.
const A: [f32; 2] = [-1863.39, 2168.08]; const B: [f32; 2] = [-1868.64, 2156.37]; const HALF: f32 = 3.38; const LONG: f32 = 11.6;
struct Face { o: Vec3, along: Vec3, out: Vec3, yaw: f32 }
fn face(g: &Game) -> Face { let (dx, dz) = (B[0] - A[0], B[1] - A[1]); let l = dx.hypot(dz); let along = Vec3::new(dx / l, 0.0, dz / l); let to = Vec3::new(-along.z, 0.0, along.x); let m = [(A[0] + B[0]) / 2.0, (A[1] + B[1]) / 2.0]; let mut y = g.land.height(m[0], m[1]); g.streets.low.each(m[0], m[1], 1.0, |o| y = y.min(o.y)); let o = Vec3::new(A[0], y, A[1]) + to * HALF + along * 0.6; Face { o, along, out: -to, yaw: to.x.atan2(-to.z) } }
/// s: metres along the wall, to the right as one looks at it; y: over the ground; kind: 0 a bucket to rest on, 1 good, 2 a crimp.
#[derive(Clone, Copy)] struct Hold { s: f32, y: f32, kind: u8 }
const COLOURS: [[f32; 3]; 3] = [[0.95, 0.62, 0.02], [0.03, 0.25, 0.75], [0.75, 0.04, 0.05]];
/// The holds, the same for everybody on one day: a new route is set every week, as they do.
fn route(week: i64) -> Vec<Hold> {
    let h = |a: i32, b: i32| hash(a + week as i32 * 97, b); let mut l = vec![Hold { s: 0.0, y: 1.75, kind: 0 }]; let mut k = 1; while l.last().unwrap().s < LONG - 0.9 { let p = *l.last().unwrap(); l.push(Hold { s: p.s + 0.55 + 0.35 * h(k, 1), y: (p.y + (h(k, 2) - 0.5) * 1.5).clamp(1.45, 2.85), kind: if k % 4 == 0 { 0 } else if h(k, 3) < 0.5 { 1 } else { 2 } }); k += 1; } let n = l.len(); l.push(Hold { s: LONG, y: 2.0, kind: 0 });
    // others beside the way: longer, but with better holds
    for j in 1..n - 1 { let p = l[j]; if p.kind == 2 { l.push(Hold { s: p.s + 0.1 * h(j as i32, 5), y: if p.y > 2.1 { p.y - 0.72 } else { p.y + 0.72 }, kind: 1 }); } } l
}
fn week(g: &Game) -> i64 { (g.clock.today() + 3).div_euclid(7) }
impl Face { fn at(&self, s: f32, y: f32, off: f32) -> Vec3 { self.o + self.along * s * SIDE + self.out * off + Vec3::Y * y + if SIDE < 0.0 { self.along * LONG } else { Vec3::ZERO } } }
/// Looking at the wall from the road, the way it runs lies to the right (1) or to the left (-1).
const SIDE: f32 = 1.0;

/// at, was: the hold of each hand; k: how far the body has followed; force: what is left in the arms; fall: seconds since the ground was touched.
pub struct Wall { f: Face, l: Vec<Hold>, at: usize, was: usize, k: f32, body: [f32; 2], force: f32, t: f32, falls: u32, fall: f32, end: f32 }
impl Wall {
    pub fn new(g: &mut Game) -> Wall { let f = face(g); g.say(t!("Along the wall"), t!("W A S D reach for the next hold that way. Yellow ones are good to rest on; the red ones cost strength. The blue lamp at the end is the goal."), 8.0); let l = route(week(g)); let b = [l[0].s, l[0].y]; Wall { f, l, at: 0, was: 0, k: 1.0, body: b, force: 1.0, t: 0.0, falls: 0, fall: 0.0, end: 0.0 } }
    /// The hold one gets to by reaching that way (right, up), if any is near enough.
    fn reach(&self, way: [f32; 2]) -> Option<usize> { let p = self.l[self.at]; self.l.iter().enumerate().filter(|(i, _)| *i != self.at).filter_map(|(i, q)| { let (a, b) = (q.s - p.s, q.y - p.y); let d = a.hypot(b); let c = (a * way[0] + b * way[1]) / d.max(0.01); (d < 1.32 && c > 0.45).then_some((i, d * (1.6 - c) )) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0) }
}
impl Pastime for Wall {
    fn step(&mut self, g: &mut Game, dt: f32, _i: &Input) -> bool {
        if self.end > 0.0 { self.end += dt; } else if self.fall > 0.0 { self.fall += dt; if self.fall > 1.7 { self.fall = 0.0; if self.falls >= 3 { g.finish(false, 0, t!("The arms are done"), t!("Chalk, water, and come back. The wall is here every day.")); return true; } self.at = 0; self.was = 0; self.k = 1.0; self.force = 1.0; self.body = [self.l[0].s, self.l[0].y]; } }
        else { self.t += dt; self.k = (self.k + dt * 3.4).min(1.0); self.force = (self.force + dt * [0.16, -0.035, -0.085][self.l[self.at].kind as usize]).min(1.0); if self.force <= 0.0 { self.fall = 0.01; self.falls += 1; g.hear("cloth", 0.7); g.hear("grit", 0.6); } }
        let (a, b) = (self.l[self.was], self.l[self.at]); let q = self.k * self.k * (3.0 - 2.0 * self.k); let to = [a.s + (b.s - a.s) * (0.25 + 0.5 * q), a.y + (b.y - a.y) * (0.25 + 0.5 * q)]; for k in 0..2 { self.body[k] = damp(self.body[k], to[k], 9.0, dt); }
        let tall = g.act.rigs.rigs[g.me.who].h; let low = if self.fall > 0.0 { (self.fall * 3.4).min(1.0) } else { 0.0 }; let foot = ((self.body[1] - tall * 1.02).max(0.12)) * (1.0 - low * low); let p = self.f.at(self.body[0], foot, 0.36 + 0.5 * low); (g.me.x, g.me.z) = (p.x, p.z); g.me.h = p.y - g.floor(p.x, p.z); g.me.yaw = self.f.yaw; g.legs(0.0, dt); g.act.own.knees.x = 0.12;
        let hand = |h: Hold| self.f.at(h.s, h.y + 0.02, 0.07); g.leisure.hands = if self.fall > 0.0 { None } else { let mid = hand(a).lerp(hand(b), q) + self.f.out * (q * (1.0 - q)); let (r, l) = if b.s >= a.s { (mid, hand(a)) } else { (hand(a), mid) }; let d = self.f.along * SIDE * 0.07; Some([r + d, l - d]) };
        let eye = self.f.at(self.body[0] - 0.9, 1.75, 4.5); let at = self.f.at(self.body[0] + 0.35, 1.55, 0.0); g.film_from(eye, at, 56.0, dt);
        if self.end > 1.6 { let pts = 60 + (self.force * 60.0) as u32 + 40u32.saturating_sub(self.t as u32 / 2) - self.falls.min(2) * 20; g.finish(true, pts, t!("The whole wall"), t!("{0} seconds. Falls: {1}. {2} points.", self.t as u32, self.falls, pts)); return true; } if self.at_goal() && self.k >= 1.0 && self.end == 0.0 { self.end = 0.01; g.hear("ding", 0.8); g.fun.roar = 0.6; } false
    }
    fn key(&mut self, g: &mut Game, c: KeyCode) { use KeyCode::*; let way = match c { KeyD | ArrowRight => [1.0, 0.0], KeyA | ArrowLeft => [-1.0, 0.0], KeyW | ArrowUp => [0.35, 0.94], KeyS | ArrowDown => [0.35, -0.94], _ => return }; if self.k < 0.8 || self.fall > 0.0 || self.end > 0.0 { return; } match self.reach(way) { Some(i) => { self.was = self.at; self.at = i; self.k = 0.0; self.force -= [0.05, 0.07, 0.10][self.l[i].kind as usize]; g.hear("cloth", 0.4); g.hear("step", 0.5); } None => { self.force -= 0.02; g.hear("click", 0.3); } } }
    fn draw(&self, g: &Game, d: &mut Draw) { if self.fall > 0.0 || self.end > 0.0 { return; } for way in [[1.0, 0.0], [0.35, 0.94], [0.35, -0.94]] { if let Some(i) = self.reach(way) { let h = self.l[i]; let r = 0.12 + 0.02 * (g.time as f32 * 6.0).sin(); for k in 0..10 { let a = k as f32 * 0.628; d.block(self.f.at(h.s + a.cos() * r, h.y + a.sin() * r, 0.03), Quat::IDENTITY, [0.012; 3], 25, [0.9, 0.95, 1.0]); } } } }
    fn write(&self, _g: &Game, p: &mut Pen, w: f32, h: f32, u: f32) { let far = (self.l[self.at].s / LONG * 100.0) as u32; head(p, w, u, &t!("{} % of the wall", far), &if self.fall > 0.0 { t!("Down. That was fall {} of 3.", self.falls) } else { match self.l[self.at].kind { 0 => t!("A bucket: rest here"), 1 => t!("A good hold"), _ => t!("A crimp: do not stay") } }); let c = if self.force > 0.35 { ink(0x3ad27a, 1.0) } else { ink(0xe0483e, 1.0) }; bar(p, foot(w, u, true) - 180.0 * u, h * 0.86, 360.0 * u, u, self.force, c, &t!("Strength")); }
    fn keys(&self) -> Vec<(&'static str, String)> { vec![("WASD", t!("reach for a hold"))] }
    fn bot(&self, _g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>) { use KeyCode::*; if self.k < 0.85 || self.fall > 0.0 || self.l[self.at].kind == 0 && self.force < 0.95 { return (vec![], vec![]); } let s = self.l[self.at].s; let best = [(KeyD, [1.0, 0.0]), (KeyW, [0.35, 0.94]), (KeyS, [0.35, -0.94])].into_iter().filter_map(|(k, w)| self.reach(w).map(|i| (k, self.l[i].s - s))).max_by(|a, b| a.1.total_cmp(&b.1)); (vec![], best.map(|b| b.0).into_iter().collect()) }
}
impl Wall { fn at_goal(&self) -> bool { self.l[self.at].s >= LONG - 0.01 } }
/// The holds on the wall, and the lamp at the end.
pub fn holds(g: &Game, d: &mut Draw) {
    let f = face(g); let q = Quat::from_rotation_y(-f.yaw); for (k, h) in route(week(g)).iter().enumerate() { let s = [0.085, 0.055, 0.030][h.kind as usize]; let tilt = Quat::from_rotation_z(hash(k as i32, 9) * 2.0 - 1.0); d.block(f.at(h.s, h.y, 0.03), q * tilt, [s, s * 0.62, 0.045], 0, COLOURS[h.kind as usize]); d.block(f.at(h.s, h.y + s * 0.2, 0.06), q * tilt, [s * 0.7, s * 0.35, 0.045], 0, COLOURS[h.kind as usize].map(|v| v * 0.7)); }
    // a hundred older ones, white with chalk, that belong to other routes
    for k in 0..90 { let h = |j| hash(k, j + 40); let (s, y) = (h(1) * LONG, 0.35 + 2.9 * h(2)); let r = 0.02 + 0.025 * h(3); let v = 0.30 + 0.35 * h(4); d.block(f.at(s, y, 0.015), q * Quat::from_rotation_z(h(5) * 3.0), [r, r * 0.6, 0.022], 0, [v, v * 0.97, v * 0.9]); }
    d.block(f.at(LONG, 2.55, 0.05), q, [0.10, 0.10, 0.04], 25, [0.1, 0.4, 1.0]);
}
