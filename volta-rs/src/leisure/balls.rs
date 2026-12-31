// Two against two over the net at Sant Sebastià, and ping-pong on the table in the Ciutadella. Both to five.
use super::*;

const TO: u32 = 5; const LATE: f32 = 0.24; const FINE: f32 = 0.11;

/// A court or a table: its middle, the way the player looks, the height of the ground. u: to the right, h: up, w: ahead.
#[derive(Clone, Copy)] struct Field { c: Vec3, yaw: f32 }
impl Field { fn at(&self, u: f32, h: f32, w: f32) -> Vec3 { let (s, o) = self.yaw.sin_cos(); self.c + Vec3::new(o * u + s * w, h, s * u - o * w) } fn q(&self) -> Quat { Quat::from_rotation_y(-self.yaw) } }
fn beach(g: &Game) -> Field { let p = PLACES[VOLLEY].at; Field { c: Vec3::new(p[0], g.floor(p[0], p[1]), p[1]), yaw: 0.41 } }
fn park(g: &Game) -> Field { let p = PLACES[TABLE].at; Field { c: Vec3::new(p[0], g.floor(p[0], p[1]), p[1]), yaw: 0.3 } }

/// From one hand to another, in a bow. Where the ground is not level, it counts from the middle.
#[derive(Clone, Copy)] struct Throw { a: Vec3, b: Vec3, t: f32, long: f32, up: f32 }
impl Throw { fn at(&self) -> Vec3 { let q = (self.t / self.long).clamp(0.0, 1.15); let p = self.a.lerp(self.b, q); Vec3::new(p.x, (p.y + 4.0 * self.up * q * (1.0 - q)).max(0.11), p.z) } fn left(&self) -> f32 { self.long - self.t } }

// ---------- volleyball
/// What the ball is doing: on its way to the player's arms, up to the mate, up to the player at the net, over the net, among the rivals, or dead.
#[derive(Clone, Copy, PartialEq)] enum Ball { In, Up, High, Over, Theirs, Dead }
/// men: the player, the mate and the two rivals, each u and w; hit: whether Space came in time, and how well; aim: where the last blow went.
pub struct Volley { f: Field, score: [u32; 2], men: [[f32; 2]; 4], go: [[f32; 2]; 4], pace: [f32; 4], steps: [f32; 4], ball: Throw, what: Ball, hit: Option<f32>, aim: f32, good: f32, hard: bool, wait: f32, mine: bool, rally: u32, word: (String, f32) }
const HOME: [[f32; 2]; 4] = [[1.9, -4.6], [-1.9, -4.4], [-1.9, 4.6], [1.9, 4.8]];
impl Volley {
    pub fn new(g: &mut Game) -> Volley {
        let f = beach(g); g.say(t!("Two against two"), t!("Run to the mark, Space when the ring closes. Your mate sets it: then Space again, with A or D to choose the corner."), 8.0);
        let v = Volley { f, score: [0; 2], men: HOME, go: HOME, pace: [0.0; 4], steps: [0.0; 4], ball: Throw { a: Vec3::ZERO, b: Vec3::ZERO, t: 0.0, long: 1.0, up: 0.0 }, what: Ball::Dead, hit: None, aim: 0.0, good: 0.0, hard: false, wait: 2.0, mine: false, rally: 0, word: (String::new(), 0.0) }; v.place(g); v
    }
    fn place(&self, g: &mut Game) { let p = self.f.at(self.men[0][0], 0.0, self.men[0][1]); (g.me.x, g.me.z) = (p.x, p.z); g.me.yaw = self.f.yaw; }
    fn send(&mut self, a: Vec3, b: Vec3, long: f32, up: f32, what: Ball) { self.ball = Throw { a, b, t: 0.0, long, up }; self.what = what; self.hit = None; }
    fn serve(&mut self, g: &mut Game) { self.go = HOME; self.rally = 0; if self.mine { let u = g.fun.r() * 5.0 - 2.5; self.aim = 0.0; self.good = 0.4; self.hard = false; self.send(Vec3::new(HOME[1][0], 1.9, -7.4), Vec3::new(u, 0.4, 5.0), 1.5, 2.4, Ball::Over); } else { self.come(g, Vec3::new(HOME[2][0], 2.0, 7.4), 1.75); } g.hear("weight", 0.8); }
    /// Over the net to somewhere on the player's side.
    fn come(&mut self, g: &mut Game, from: Vec3, long: f32) { let (a, b) = (g.fun.r(), g.fun.r()); let to = [(self.men[0][0] + (a - 0.5) * 5.2).clamp(-3.2, 3.4), -2.6 - 4.2 * b]; self.send(from, Vec3::new(to[0], 0.75, to[1]), (long - 0.04 * self.rally as f32).max(1.15), 2.6, Ball::In); self.rally += 1; self.go[1] = [-1.0 - to[0].signum() * 0.4, -1.7]; }
    fn point(&mut self, g: &mut Game, mine: bool, word: String) { if self.what == Ball::Dead { return; } self.what = Ball::Dead; self.score[!mine as usize] += 1; self.mine = mine; self.wait = 1.9; self.word = (word, 1.7); if mine { g.fun.roar = 0.6; g.hear("ding", 0.5); } else { g.hear("grit", 0.7); } }
}
impl Pastime for Volley {
    fn step(&mut self, g: &mut Game, dt: f32, i: &Input) -> bool {
        self.word.1 -= dt; self.ball.t += dt; let left = self.ball.left();
        // the player runs where the keys say, and to the net by themselves for the last blow
        let (mut u, mut w) = ((i.right as i32 - i.left as i32) as f32, (i.go as i32 - i.brake as i32) as f32); if self.what == Ball::High { let (a, b) = (self.ball.b.x - self.men[0][0], self.ball.b.z - 0.5 - self.men[0][1]); let l = a.hypot(b); (u, w) = if l > 0.15 { (a / l, b / l) } else { (0.0, 0.0) }; } let l = u.hypot(w).max(1.0); let v = if u != 0.0 || w != 0.0 { 4.4 } else { 0.0 }; let me = &mut self.men[0]; me[0] = (me[0] + u / l * v * dt).clamp(-4.6, 4.6); me[1] = (me[1] + w / l * v * dt).clamp(-8.0, -0.7); self.place(g); g.legs(v, dt);
        for k in 1..4 { let (a, b) = (self.go[k][0] - self.men[k][0], self.go[k][1] - self.men[k][1]); let l = a.hypot(b); let v = if l > 0.12 { (l * 4.0).min(4.2) } else { 0.0 }; self.pace[k] = v; self.steps[k] = (self.steps[k] + v * dt / 1.45).fract(); if v > 0.0 { self.men[k][0] += a / l * v * dt; self.men[k][1] += b / l * v * dt; } }
        let me = self.men[0]; let near = |b: Vec3, r: f32| (b.x - me[0]).hypot(b.z - me[1]) < r;
        match self.what {
            Ball::In => { if let Some(q) = self.hit.filter(|_| left <= 0.0) { self.good = q; g.hear("weight", 0.9); let from = self.ball.b + Vec3::Y * 0.2; self.send(from, Vec3::new(self.men[1][0] + 0.2, 2.1, self.men[1][1]), 1.15, 1.7 + q * 0.6, Ball::Up); g.act.own.gest = Some(("clap", 0.6, 0.25)); } else if left < -LATE { let a = near(self.ball.b, 1.5); self.point(g, false, if a { t!("Too late") } else { t!("Out of reach") }); } }
            Ball::Up => if left <= 0.0 { g.hear("weight", 0.6); let u = (self.men[0][0] * 0.5).clamp(-1.6, 2.0); let q = self.good; self.send(self.ball.b, Vec3::new(u, 2.45, -0.75), 1.05 + 0.25 * q, 1.0 + 0.5 * q, Ball::High); self.go[1] = [-2.0, -3.2]; },
            Ball::High => { if let Some(q) = self.hit.filter(|_| left <= 0.0) { self.good = q; self.hard = q > 0.9; g.hear("thud", 0.6); let r = g.fun.r(); let to = Vec3::new(self.aim * 3.1 + (r - 0.5) * 1.2, 0.3, 4.6 + 2.0 * r); self.send(self.ball.b, to, if self.hard { 0.62 } else { 1.0 }, if self.hard { 0.0 } else { 0.8 }, Ball::Over); let k = if (self.go[2][0] - to.x).abs() < (self.go[3][0] - to.x).abs() { 2 } else { 3 }; self.go[k] = [to.x, to.z]; g.me.vy = 0.0; } else if left < -LATE { self.point(g, false, t!("Into the sand, on your side")); } g.me.h = if self.hit.is_some() || self.ball.left().abs() < 0.2 && self.what == Ball::High { damp(g.me.h, 0.55, 12.0, dt) } else { damp(g.me.h, 0.0, 9.0, dt) }; }
            Ball::Over => { g.me.h = damp(g.me.h, 0.0, 7.0, dt); if left <= 0.0 { let b = self.ball.b; let d = (2..4).map(|k| (self.men[k][0] - b.x).hypot(self.men[k][1] - b.z)).fold(9.0, f32::min); let safe = 1.05 - 0.22 * d - if self.hard { 0.30 } else { 0.0 } - 0.05 * self.rally as f32; if g.fun.r() < safe { g.hear("weight", 0.7); self.send(b, Vec3::new(g.fun.r() * 3.0 - 1.5, 2.3, 1.6), 1.3, 1.9, Ball::Theirs); self.go[2] = [self.ball.b.x - 0.4, 2.0]; self.go[3] = HOME[3]; } else { self.point(g, true, if self.hard { t!("What a spike!") } else { t!("Nobody got there") }); } } }
            Ball::Theirs => if left <= 0.0 { g.hear("weight", 0.8); if g.fun.r() < 0.10 { self.point(g, true, t!("Into the net")); } else { let from = self.ball.b; self.come(g, from, 1.5); self.go[2] = HOME[2]; } },
            Ball::Dead => { g.me.h = damp(g.me.h, 0.0, 7.0, dt); self.wait -= dt; if self.wait < 0.0 { if self.score.iter().any(|s| *s >= TO) { let [a, b] = self.score; let pts = a * 15 + if a > b { 40 } else { 0 }; g.finish(a > b, pts, format!("{a} – {b}"), if a > b { t!("They want another one, after a swim. {} points.", pts) } else { t!("The sand is hot, and they live here. {} points.", pts) }); return true; } self.serve(g); } }
        }
        // the arms go to the ball
        let b = self.ball.at(); let high = matches!(self.what, Ball::High) && left < 0.5; g.leisure.hands = if self.what == Ball::In && left < 0.55 && near(self.ball.b, 2.2) { let y = g.me.yaw; let p = self.f.at(me[0], 0.78, me[1] + 0.42); let s = Vec3::new(y.cos(), 0.0, y.sin()) * 0.05; Some([p + s, p - s]) } else if high { let p = self.f.at(b.x, b.y.min(2.6) + g.me.h * 0.2, b.z); let l = self.f.at(me[0] - 0.35, 1.6 + g.me.h, me[1] + 0.3); Some([p, l]) } else { None };
        let eye = self.f.at(me[0] * 0.55, 3.5, me[1].min(-3.0) - 6.2); let at = self.f.at(me[0] * 0.35, 1.5, 1.5); g.film_from(eye, at, 58.0, dt); false
    }
    fn key(&mut self, g: &mut Game, c: KeyCode) {
        if c != KeyCode::Space || self.hit.is_some() { return; } let left = self.ball.left(); let me = self.men[0]; let b = self.ball.b; let near = (b.x - me[0]).hypot(b.z - me[1]);
        match self.what { Ball::In if near < 1.5 && left < 0.7 => if left.abs() < LATE { self.hit = Some(if left.abs() < FINE { 1.0 } else { 0.4 }); } else { self.point(g, false, t!("Too early")); }, Ball::High if left < 0.7 => if left.abs() < LATE { self.hit = Some(if left.abs() < FINE { 1.0 } else { 0.4 }); let k = |c: KeyCode| g.keys.contains(&c); self.aim = (k(KeyCode::KeyD) || k(KeyCode::ArrowRight)) as i32 as f32 - (k(KeyCode::KeyA) || k(KeyCode::ArrowLeft)) as i32 as f32; } else { self.point(g, false, t!("Into the net")); }, _ => {} }
    }
    fn draw(&self, _g: &Game, d: &mut Draw) {
        let b = self.ball.at(); let p = self.f.at(b.x, b.y, b.z); d.orb(p, 0.115, [0.85, 0.72, 0.10]); d.tube(p - Vec3::Y * 0.02, p + Vec3::Y * 0.02, 0.117, 0.117, 0, [0.06, 0.20, 0.55]);
        if self.what == Ball::In { let q = self.ball.b; let near = (q.x - self.men[0][0]).hypot(q.z - self.men[0][1]) < 1.5; let c = if near { [0.05, 0.85, 0.25] } else { [1.0, 0.65, 0.02] }; for k in 0..20 { let a = k as f32 * 0.314; d.block(self.f.at(q.x + a.cos() * 0.8, 0.02, q.z + a.sin() * 0.8), self.f.q() * Quat::from_rotation_y(-a), [0.03, 0.015, 0.10], 25, c); } }
    }
    fn people(&self, g: &Game, l: &mut Vec<Actor>) { let day = g.clock.today() as i32; for k in 1..4 { let m = self.men[k]; let p = self.f.at(m[0], 0.0, m[1]); let ahead = if k == 1 { self.f.yaw } else { self.f.yaw + std::f32::consts::PI }; let b = self.ball.at(); let near = (b.x - m[0]).hypot(b.z - m[1]) < 1.4; l.push(g.somebody(k as u32, day * 7 + k as i32 * 13, p, ahead, self.pace[k], self.steps[k], if near && self.what != Ball::Dead { Some("wave") } else { None })); } }
    fn write(&self, _g: &Game, p: &mut Pen, w: f32, h: f32, u: f32) { let what = if self.word.1 > 0.0 { self.word.0.clone() } else { match self.what { Ball::In => t!("Yours: run to the mark"), Ball::Up => t!("Your mate has it"), Ball::High => t!("Now, over the net"), _ => t!("First to {}", TO) } }; head(p, w, u, &format!("{} – {}", self.score[0], self.score[1]), &what); if matches!(self.what, Ball::In | Ball::High) && self.hit.is_none() { closing(p, w / 2.0, h * 0.78, u, self.ball.left(), FINE); } }
    fn keys(&self) -> Vec<(&'static str, String)> { vec![("WASD", t!("run, and choose the corner")), ("Space", t!("hit"))] }
    fn bot(&self, _g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>) {
        use KeyCode::*; let mut l = Vec::new(); let b = self.ball.b; let m = self.men[0]; match self.what { Ball::In => { if b.x > m[0] + 0.2 { l.push(KeyD); } if b.x < m[0] - 0.2 { l.push(KeyA); } if b.z > m[1] + 0.2 { l.push(KeyW); } if b.z < m[1] - 0.2 { l.push(KeyS); } } Ball::High => l.push(if self.men[2][0] + self.men[3][0] > 0.0 { KeyA } else { KeyD }), _ => {} }
        (l, if matches!(self.what, Ball::In | Ball::High) && self.hit.is_none() && self.ball.left().abs() < 0.06 { vec![Space] } else { vec![] })
    }
}
/// Posts, net and lines.
pub fn net(g: &Game, d: &mut Draw) {
    let f = beach(g); let q = f.q(); let white = [0.85, 0.85, 0.82]; for s in [-1.0f32, 1.0] { d.tube(f.at(5.0 * s, -0.1, 0.0), f.at(5.0 * s, 2.55, 0.0), 0.05, 0.045, 3, [0.45, 0.46, 0.48]); d.block(f.at(4.0 * s, 0.015, 0.0), q, [0.03, 0.012, 8.0], 0, [0.04, 0.16, 0.45]); d.block(f.at(0.0, 0.015, 8.0 * s), q, [4.0, 0.012, 0.03], 0, [0.04, 0.16, 0.45]); }
    for y in [2.40, 1.45] { d.block(f.at(0.0, y, 0.0), q, [5.0, 0.035, 0.006], 0, white); } for k in 0..=40 { d.block(f.at(k as f32 * 0.25 - 5.0, 1.92, 0.0), q, [0.006, 0.47, 0.003], 0, [0.10, 0.10, 0.11]); } for k in 0..5 { d.block(f.at(0.0, 1.62 + k as f32 * 0.16, 0.0), q, [5.0, 0.006, 0.003], 0, [0.10, 0.10, 0.11]); }
}

// ---------- ping-pong
/// lane: -1, 0 or 1, where the ball comes down; mine: it is on its way to the player; pace: seconds from bat to bat.
pub struct Table { f: Field, score: [u32; 2], a: Vec3, b: Vec3, t: f32, long: f32, mine: bool, lane: i32, hit: Option<(f32, i32)>, x: [f32; 2], n: u32, wait: f32, word: (String, f32), served: bool, dead: bool }
const HALF: [f32; 2] = [0.76, 1.37]; const HIGH: f32 = 0.76; const WIDE: f32 = 0.62;
impl Table {
    pub fn new(g: &mut Game) -> Table { let f = park(g); g.say(t!("Ping-pong"), t!("A and D reach to the sides, Space hits when the ring closes. A good ball goes to the other corner, and it gets faster."), 8.0); let p = f.at(0.0, 0.0, -HALF[1] - 0.75); (g.me.x, g.me.z) = (p.x, p.z); g.me.yaw = f.yaw; Table { f, score: [0; 2], a: Vec3::ZERO, b: Vec3::ZERO, t: 0.0, long: 1.0, mine: false, lane: 0, hit: None, x: [0.0; 2], n: 0, wait: 2.2, word: (String::new(), 0.0), served: false, dead: true } }
    fn to(&mut self, from: Vec3, lane: i32, mine: bool, long: f32) { let s = if mine { -1.0 } else { 1.0 }; self.a = from; self.b = Vec3::new(lane as f32 * WIDE, HIGH + 0.24, s * (HALF[1] + 0.28)); self.lane = lane; self.mine = mine; self.long = long; self.t = 0.0; self.hit = None; self.n += 1; self.dead = false; }
    /// Where the ball is: down on the other half, and up again to the bat.
    fn ball(&self) -> Vec3 { let q = (self.t / self.long).clamp(0.0, 1.2); let p = self.a.lerp(self.b, q); let y = HIGH + 0.02; let bounce = 0.66; let h = if q < bounce { let k = q / bounce; let a = self.a.y - y; a * (1.0 - k) + 4.0 * 0.20 * k * (1.0 - k) } else { let k = (q - bounce) / (1.0 - bounce); (self.b.y - y) * k + 4.0 * 0.05 * k * (1.0 - k) }; Vec3::new(p.x, y + h.max(0.0), p.z) }
    fn point(&mut self, g: &mut Game, mine: bool, word: String) { if self.dead { return; } self.dead = true; self.score[!mine as usize] += 1; self.wait = 1.6; self.word = (word, 1.5); if mine { g.hear("ding", 0.5); g.fun.roar = 0.3; } else { g.hear("grit", 0.5); } }
}
fn lane(g: &Game) -> i32 { let k = |c: KeyCode| g.keys.contains(&c); (k(KeyCode::KeyD) || k(KeyCode::ArrowRight)) as i32 - (k(KeyCode::KeyA) || k(KeyCode::ArrowLeft)) as i32 }
impl Pastime for Table {
    fn step(&mut self, g: &mut Game, dt: f32, _i: &Input) -> bool {
        self.word.1 -= dt; let was = self.t / self.long; self.t += dt; if was < 0.66 && self.t / self.long >= 0.66 && !self.dead { g.hear("boule", 0.25); }
        let l = lane(g); self.x[0] = damp(self.x[0], l as f32 * WIDE * 0.8, 11.0, dt); self.x[1] = damp(self.x[1], if self.mine || self.dead { 0.0 } else { self.lane as f32 * WIDE * 0.8 }, 7.0, dt); let p = self.f.at(self.x[0], 0.0, -HALF[1] - 0.75); let moved = (p.x - g.me.x).hypot(p.z - g.me.z) / dt.max(1e-4); (g.me.x, g.me.z) = (p.x, p.z); g.me.yaw = self.f.yaw; g.legs(if moved > 0.3 { 1.2 } else { 0.0 }, dt);
        let left = self.long - self.t; if self.dead { self.wait -= dt; if self.wait < 0.0 { if self.score.iter().any(|s| *s >= TO) { let [a, b] = self.score; let pts = a * 12 + if a > b { 30 } else { 0 }; g.finish(a > b, pts, format!("{a} – {b}"), if a > b { t!("He puts the bat down and shakes your hand. {} points.", pts) } else { t!("He is seventy-four, and he comes every day. {} points.", pts) }); return true; } self.n = 0; self.served = !self.served; let r = (g.fun.r() * 2.99) as i32 - 1; self.to(Vec3::new(0.0, HIGH + 0.3, HALF[1] + 0.3), r, true, 1.25); g.hear("boule", 0.4); } }
        else if self.mine { if let Some((q, to)) = self.hit.filter(|_| left <= 0.0) { g.hear("boule", 0.5); let from = self.b; self.to(from, to, false, if q > 0.9 { 0.72 } else { 0.95 }); } else if left < -LATE { let a = l == self.lane; self.point(g, false, if a { t!("Too late") } else { t!("Out of reach") }); } }
        else if left <= 0.0 { let far = (self.lane as f32 * WIDE * 0.8 - self.x[1]).abs(); let safe = 0.98 - 0.035 * self.n as f32 - far * 0.9 - if self.long < 0.8 { 0.12 } else { 0.0 }; if g.fun.r() < safe { g.hear("boule", 0.5); let r = (g.fun.r() * 2.99) as i32 - 1; let from = self.b; self.to(from, r, true, (1.12 - 0.035 * self.n as f32).max(0.66)); } else { let word = if g.fun.r() < 0.5 { t!("Past him") } else { t!("Into the net") }; self.point(g, true, word); } }
        let b = self.ball(); let near = self.mine && !self.dead && left < 0.4 && l == self.lane; let h = if near { self.f.at(b.x, b.y, -HALF[1] - 0.32) } else { self.f.at(self.x[0] + 0.25, HIGH + 0.22, -HALF[1] - 0.42) }; g.leisure.hands = Some([h, self.f.at(self.x[0] - 0.26, HIGH + 0.10, -HALF[1] - 0.50)]);
        let (eye, at) = (self.f.at(self.x[0] * 0.3 + 0.7, 2.45, -HALF[1] - 3.1), self.f.at(0.0, 0.85, 0.3)); g.film_from(eye, at, 50.0, dt); false
    }
    fn key(&mut self, g: &mut Game, c: KeyCode) { if c != KeyCode::Space || !self.mine || self.dead || self.hit.is_some() { return; } let left = self.long - self.t; if left > 0.45 { return; } let l = lane(g); if l != self.lane { self.point(g, false, t!("Out of reach")); } else if left.abs() < LATE { let r = (g.fun.r() * 2.99) as i32 - 1; self.hit = Some((if left.abs() < FINE { 1.0 } else { 0.4 }, if left.abs() < FINE { -l } else { r })); } else { self.point(g, false, t!("Too early")); } }
    fn draw(&self, g: &Game, d: &mut Draw) { let b = self.ball(); if !self.dead || self.word.1 > 0.8 { d.orb(self.f.at(b.x, b.y, b.z), 0.024, [0.95, 0.60, 0.10]); } let bat = |d: &mut Draw, p: Vec3, s: f32| { let q = self.f.q(); d.block(p, q, [0.012, 0.06, 0.012], 2, [0.45, 0.25, 0.10]); let c = p + Vec3::Y * 0.13; let n = self.f.at(0.0, 0.0, 1.0) - self.f.at(0.0, 0.0, 0.0); d.tube(c - n * 0.008, c + n * 0.008, 0.078, 0.078, 0, if s > 0.0 { [0.60, 0.03, 0.03] } else { [0.03, 0.03, 0.04] }); }; if let Some(h) = g.leisure.hands { bat(d, h[0], 1.0); } let p = self.f.at(self.x[1] - 0.25, HIGH + 0.30, HALF[1] + 0.40); bat(d, p, -1.0); }
    fn people(&self, g: &Game, l: &mut Vec<Actor>) { let who = g.cast.iter().position(|c| c.contains("old_man")).unwrap_or(0); let mut a = g.somebody(1, 5, self.f.at(self.x[1], 0.0, HALF[1] + 0.75), self.f.yaw + std::f32::consts::PI, 0.0, 0.0, Some("rose")); a.who = who; a.look = 2; a.she = false; l.push(a); }
    fn write(&self, _g: &Game, p: &mut Pen, w: f32, h: f32, u: f32) { let what = if self.word.1 > 0.0 { self.word.0.clone() } else if self.mine && !self.dead { match self.lane { -1 => t!("Left: hold A"), 1 => t!("Right: hold D"), _ => t!("Straight at you") } } else { t!("First to {}", TO) }; head(p, w, u, &format!("{} – {}", self.score[0], self.score[1]), &what); if self.mine && !self.dead && self.hit.is_none() { closing(p, w / 2.0 + self.lane as f32 * 190.0 * u, h * 0.80, u, self.long - self.t, FINE); } }
    fn keys(&self) -> Vec<(&'static str, String)> { vec![("A D", t!("reach to the sides")), ("Space", t!("hit"))] }
    fn bot(&self, _g: &Game) -> (Vec<KeyCode>, Vec<KeyCode>) { use KeyCode::*; let go = self.mine && !self.dead; (if go { match self.lane { -1 => vec![KeyA], 1 => vec![KeyD], _ => vec![] } } else { vec![] }, if go && self.hit.is_none() && (self.long - self.t).abs() < 0.05 { vec![Space] } else { vec![] }) }
}
/// The table: concrete, as the city sets them, with a net of steel.
pub fn table(g: &Game, d: &mut Draw) { let f = park(g); let q = f.q(); d.block(f.at(0.0, HIGH - 0.03, 0.0), q, [HALF[0], 0.03, HALF[1]], 0, [0.03, 0.17, 0.30]); for s in [-1.0f32, 1.0] { d.block(f.at(0.0, HIGH * 0.5 - 0.05, 0.75 * s), q, [0.45, HIGH * 0.5, 0.09], 0, [0.42, 0.41, 0.39]); d.block(f.at((HALF[0] - 0.012) * s, HIGH + 0.001, 0.0), q, [0.012, 0.002, HALF[1]], 0, [0.8; 3]); d.block(f.at(0.0, HIGH + 0.001, (HALF[1] - 0.012) * s), q, [HALF[0], 0.002, 0.012], 0, [0.8; 3]); } d.block(f.at(0.0, HIGH + 0.001, 0.0), q, [0.003, 0.002, HALF[1]], 0, [0.8; 3]); d.block(f.at(0.0, HIGH + 0.075, 0.0), q, [HALF[0] + 0.10, 0.075, 0.006], 3, [0.35, 0.36, 0.38]); }
