// The hire bike, ported from src/bike.js: same constants, same substeps, same collision.
use crate::world::{seg_dist, Land, Streets};

const CRUISE: f32 = 5.35;
const SPRINT: f32 = 11.05;
const POWER: f32 = 3.5;
const MOTOR: f32 = 9.0;
const DRAG: f32 = 0.0034;
const WALK: f32 = 1.6; // metres a second, backwards on foot

pub fn clamp(v: f32, a: f32, b: f32) -> f32 { v.max(a).min(b) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn damp(a: f32, b: f32, k: f32, dt: f32) -> f32 { lerp(a, b, 1.0 - (-k * dt).exp()) }
pub fn angle_to(a: f32, b: f32) -> f32 {
    let mut d = (b - a) % (std::f32::consts::TAU);
    if d > std::f32::consts::PI { d -= std::f32::consts::TAU; }
    if d < -std::f32::consts::PI { d += std::f32::consts::TAU; }
    d
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub go: bool, pub brake: bool, pub left: bool, pub right: bool,
    pub sprint: bool, pub skid: bool, pub back: bool, pub hop: bool, /** the key of the hop, for as long as it is held */ pub lift: bool,
}

pub struct Bike {
    pub x: f32, pub z: f32, pub yaw: f32, pub v: f32, pub steer: f32, pub lean: f32,
    pub pitch: f32, pub y: f32, pub vy: f32, pub air: f32, pub crank: f32, pub effort: f32,
    pub stand: f32, pub skid: f32, pub slip: f32, pub dist: f32, pub bump: f32,
    pub look: f32, pub view: u8, pub cam_yaw: f32, pub cam_pitch: f32, pub slope: f32,
    pub stuck: f32, pub jolt: f32,
    // feel state (src/feel.js, the parts the camera reads)
    lean_s: [f32; 2], dip: [f32; 2], head: f32, acc: f32, pv: f32,
    foot: f32, still: f32, pub cadence: f32, pub hit: f32, gear: u8, ease: f32, lift: f32, tilt: f32,
    walk: bool, from_rest: bool, rest: f32, brake_held: f32,
    // chase camera state (feel.js chase)
    back: Option<(f32, f32, f32, f32, f32)>, // x, z, a, d, y
}

impl Default for Bike {
    fn default() -> Bike {
        Bike { x: 0.0, z: 0.0, yaw: 0.0, v: 0.0, steer: 0.0, lean: 0.0, pitch: 0.0, y: 0.0, vy: 0.0, air: 0.0, crank: 0.0, effort: 0.0, stand: 0.0, skid: 0.0, slip: 0.0, dist: 0.0, bump: 0.0, look: 0.0, view: 1, cam_yaw: 0.0, cam_pitch: 0.0, slope: 0.0, stuck: 0.0, jolt: 0.0, lean_s: [0.0, 0.0], dip: [0.0, 0.0], head: 0.0, acc: 0.0, pv: 0.0, foot: 0.0, still: 0.0, cadence: 0.0, hit: 0.0, gear: 1, ease: 0.0, lift: 0.0, tilt: 0.0, walk: false, from_rest: false, rest: 0.0, brake_held: 0.0, back: None }
    }
}

impl Bike {
    pub fn lift_now(&self) -> f32 { self.lift }
    pub fn tilt_now(&self) -> f32 { self.tilt }
    pub fn place(&mut self, x: f32, z: f32, yaw: f32, s: &Streets, _: &Land) {
        self.x = x; self.z = z; self.yaw = yaw; self.cam_yaw = yaw; self.v = 0.0;
        self.steer = 0.0; self.lean = 0.0; self.y = wheel_height(s, x, z);
        self.bump = 0.0; self.jolt = 0.0; self.vy = 0.0; self.look = 0.0; self.cam_pitch = 0.0;
        self.back = None;
    }
    pub fn fwd(&self) -> (f32, f32) { (self.yaw.sin(), -self.yaw.cos()) }

    /** S while standing (Bike.backing): brakes held at a stop, or braking from a stop. */
    fn backing(&mut self, dt: f32, i: &Input) -> bool {
        if i.brake && self.brake_held <= dt * 1.5 { self.from_rest = self.v.abs() < 0.5; }
        self.rest = if self.v.abs() < 0.12 { self.rest + dt } else { 0.0 };
        self.walk = i.brake && !i.go && self.air <= 0.0
            && (self.walk || (self.v < 0.15 && (self.from_rest || self.rest > 0.3)));
        self.walk
    }

    /** Bike.update: substeps, then the feel that only shapes the picture. */
    pub fn update(&mut self, dt: f32, i: &Input, s: &Streets, land: &Land) {
        let walk = self.backing(dt, i);
        self.brake_held = if i.brake { self.brake_held + dt } else { 0.0 };
        let max_speed = self.v.abs() + (4.6 * 1.45 + 9.81) * dt;
        let n = (1).max((dt / 0.02).ceil() as usize).max((max_speed * dt / 0.2).ceil() as usize);
        for k in 0..n {
            let surf = s.surface(self.x, self.z);
            let grass = surf == 2 || surf == 3;
            self.r#move(dt / n as f32, i, s, land, walk, grass, k == 0 && i.hop);
        }
        self.bump = damp(self.bump, 0.0, 9.0, dt);
        self.pitch = damp(self.pitch, if self.air > 0.0 { clamp(self.vy * 0.07, -0.16, 0.2) } else if i.brake && self.v > 1.0 { -0.012 } else { 0.0 }, 9.0, dt);
        self.feel_update(dt, i, s, land);
    }

    /** Bike.move, line for line. */
    fn r#move(&mut self, dt: f32, i: &Input, s: &Streets, land: &Land, walk: bool, grass: bool, hop: bool) {
        self.stand = damp(self.stand, if i.sprint && i.go { 1.0 } else { 0.0 }, 5.0, dt);
        let top = lerp(CRUISE, SPRINT, self.stand) * (if grass { 0.7 } else { 1.0 });
        let (ux, uz) = self.fwd();
        let hill = land.slope(self.x, self.z, ux, uz, 0.56);
        self.slope = damp(self.slope, hill.atan(), 14.0, dt);
        self.effort = damp(self.effort, if i.go { 1.0 } else { 0.0 }, 4.0, dt);
        if self.air <= 0.0 {
            let mut a = if i.go {
                (4.6 * (1.0 + self.stand * 0.45) * clamp(1.08 - self.v / top, 0.0, 1.0))
                    .min(lerp(POWER, MOTOR, self.stand) / self.v.max(0.8))
            } else { 0.0 };
            if !walk && (i.go || self.v.abs() > 0.3) { a -= 9.81 * hill.atan().sin(); }
            a -= 0.055 + self.v * self.v * DRAG + (if grass { 0.35 } else { 0.0 }) * clamp(self.v, 0.0, 1.0);
            if i.brake {
                a -= if self.v > 0.05 { 7.6 } else { 0.0 };
                if self.v < 0.15 { a = a.max(-1.0); }
            }
            if i.skid && self.v > 2.0 { a -= 3.4; }
            self.v += a * dt;
            if walk {
                self.v = damp(self.v, -WALK * clamp(1.1 + hill * 2.5, 0.6, 1.0), 9.0, dt);
            } else if self.v < 0.0 {
                self.v = 0.0f32.min(self.v + 6.0 * dt);
            } else if i.brake && self.v < 0.1 && !i.go {
                self.v = damp(self.v, 0.0, 3.0, dt);
            }
        }
        self.skid = damp(self.skid, if i.skid && self.v > 2.0 { 1.0 } else { 0.0 }, 8.0, dt);
        // steer sets a lean; the lean sets the turn, as on a real bike
        let lim = lerp(0.62, 0.085, (clamp(self.v / 9.0, 0.0, 1.0)).powf(0.55)) * (1.0f32.min(9.0 / self.v.max(1.0))).powf(0.7);
        self.steer = damp(self.steer, i.steer() * lim, 5.5, dt);
        let rate = self.v * self.steer.tan() / 1.11 * (1.0 + self.skid * 0.7);
        self.yaw += (if self.air > 0.0 { 0.0 } else { rate }) * dt;
        self.slip = damp(self.slip, self.skid * self.steer.signum() * 0.5, 5.0, dt);
        let (fx, fz) = self.fwd();
        let (ox, oz) = (self.x, self.z);
        self.x += fx * self.v * dt;
        self.z += fz * self.v * dt;
        let mut p = [self.x, self.z];
        if let Some(crate::world::Hit { nx, nz }) = s.resolve(&mut p, 0.42) {
            self.hit = self.v.abs();
            if walk {
                // swing: lift the back wheel round towards the open side
                if self.yaw.sin() * nx - self.yaw.cos() * nz > 0.05 {
                    self.yaw += clamp(angle_to(self.yaw, (-nz).atan2(nx)), -1.0, 1.0) * 2.4 * dt;
                }
            } else {
                let into = -(fx * nx + fz * nz) * (if self.v != 0.0 { self.v.signum() } else { 1.0 });
                if into > 0.55 {
                    self.v *= -0.12;
                } else if into > 0.0 {
                    self.v *= 1.0 - into * 1.6 * dt * 6.0;
                    self.yaw += angle_to(self.yaw, nx.atan2(-nz)) * clamp(into, 0.0, 0.4) * dt * 3.0;
                }
            }
        }
        self.x = p[0]; self.z = p[1];
        let gone = ((self.x - ox).powi(2) + (self.z - oz).powi(2)).sqrt();
        self.dist += gone;
        self.stuck = if walk && gone < 0.25 * WALK * dt { self.stuck + dt } else { 0.0 };
        let g = wheel_height(s, self.x + fx * 0.3, self.z + fz * 0.3);
        if hop && self.air <= 0.0 && self.y <= g + 0.03 { self.vy = 2.9; self.air = 0.01; }
        if self.air > 0.0 {
            self.air += dt;
            self.vy -= 9.81 * dt;
            self.y += self.vy * dt;
            if self.y <= g && self.vy < 0.0 { self.y = g; self.air = 0.0; self.bump = -0.07f32.min(-self.vy * 0.02); }
        } else {
            self.y = damp(self.y, g, 22.0, dt);
        }
    }

    /** The parts of src/feel.js that move the camera: lean spring, gears, head height. */
    fn feel_update(&mut self, dt: f32, i: &Input, s: &Streets, land: &Land) {
        let v = self.v.abs();
        self.acc = damp(self.acc, if dt > 0.0 { clamp((self.v - self.pv) / dt, -9.0, 6.0) } else { 0.0 }, 9.0, dt);
        self.pv = self.v;
        self.jolt = damp(self.jolt, 0.0, 7.0, dt);
        // three hub gears: legs slow down at each change up
        let g = self.gear;
        if i.go && g < 3 && v > [0.0, 4.2, 8.2][g as usize] { self.gear += 1; self.ease = 0.22; }
        else if g > 1 && v < [0.0, 0.0, 3.3, 7.0][g as usize] { self.gear -= 1; self.ease = 0.22; }
        self.ease = 0.0f32.max(self.ease - dt);
        self.cadence = damp(self.cadence, if i.go { (1.2f32).max(v * [0.0, 0.95, 0.68, 0.57][self.gear as usize]) * (if self.ease > 0.0 { 0.55 } else { 1.0 }) } else { 0.0 }, if i.go { 7.0 } else { 12.0 }, dt);
        self.crank += self.cadence * dt;
        self.still = if v < 0.25 || self.walk { if !i.go && self.air <= 0.0 { self.still + dt } else { 0.0 } } else { 0.0 };
        self.foot = damp(self.foot, if self.still > 0.12 { 1.0 } else { 0.0 }, if self.still > 0.0 { 6.0 } else { 9.0 }, dt);
        // weight: the bike swings into the lean and settles
        let target = if self.air > 0.0 { self.lean_s[0] } else { clamp((self.v * self.turn_rate() / 9.81).atan(), -0.62, 0.62) };
        self.lean_s = spring(self.lean_s, target, 8.5, 0.78, dt);
        self.lean = self.lean_s[0];
        let (fx, fz) = self.fwd();
        let h0 = land.floor(self.x, self.z);
        let level = |x: f32, z: f32| wheel_height(s, x, z) + land.floor(x, z) - h0;
        let hf = level(self.x + fx * 0.56, self.z + fz * 0.56);
        let hr = level(self.x - fx * 0.55, self.z - fz * 0.55);
        self.tilt = damp(self.tilt, if self.air > 0.0 { self.slope } else { ((hf - hr) / 1.11).atan() }, 26.0, dt);
        self.lift = damp(self.lift, if self.air > 0.0 { 0.0 } else { (hf + hr) / 2.0 - self.y }, 26.0, dt);
        self.head = if self.head == 0.0 || (self.head - self.y).abs() > 1.5 { self.y } else { damp(self.head, self.y, if self.air > 0.0 { 30.0 } else { 11.0 }, dt) };
        self.dip = spring(self.dip, clamp(-self.acc / 7.6, -0.45, 1.0), 10.0, 0.8, dt);
    }
    fn turn_rate(&self) -> f32 { self.v * self.steer.tan() / 1.11 }
}

impl Input {
    fn steer(&self) -> f32 { (if self.right { 1.0 } else { 0.0 }) - (if self.left { 1.0 } else { 0.0 }) }
}

/** A weight on a spring: [place, speed], as in src/feel.js. */
fn spring(s: [f32; 2], to: f32, w: f32, z: f32, dt: f32) -> [f32; 2] {
    let n = ((dt * w / 0.4).ceil() as usize).max(1);
    let h = dt / n as f32;
    let (mut p, mut v) = (s[0], s[1]);
    for _ in 0..n {
        v += (w * w * (to - p) - 2.0 * z * w * v) * h;
        p += v * h;
    }
    [p, v]
}

/// Height of the ground under a wheel above the land.
pub fn wheel_height(s: &Streets, x: f32, z: f32) -> f32 { s.step(x, z) }

/** The chase camera of feel.js chase(), and the rider's eyes of eyes(). Returns
 *  (position, yaw, pitch, roll, fov). */
pub fn camera(b: &mut Bike, s: &Streets, dt: f32, look: f32) -> ([f32; 3], f32, f32, f32, f32) {
    let v = b.v.abs();
    if b.view == 0 {
        // through the rider's eyes
        let st = b.stand;
        let push = b.effort;
        let d = b.dip[0];
        let vx = (b.crank.sin() * (0.003 + 0.017 * st)) * push - b.foot * 0.024;
        let mut vy = 1.58 + st * 0.07 + b.bump * 0.4 - (b.crank * 2.0).cos() * (0.0018 + 0.0065 * st) * push - d * 0.02 + (0.0 - b.lift) * 0.35;
        let vz = 0.43 - st * 0.12 - d * 0.045;
        vy -= b.foot * 0.055;
        // rotate the offset by the bike's euler (pitch, -yaw, -lean), YXZ
        let (p_, y_, r_) = (b.pitch * 0.7 + b.slope, -b.yaw - b.slip, -(b.lean * 0.86));
        let (vx, vy, vz) = rot_yxz(vx, vy, vz, p_, y_, r_);
        let fov = 66.0 + v * 0.55; // main damps it
        return ([b.x + vx, b.head + vy, b.z + vz], b.cam_yaw + look, -0.165 + b.slope * look.cos() + b.cam_pitch + b.pitch * 0.4 - d * 0.022, -b.lean * 0.2, fov);
    }
    // from behind: hangs on a soft line
    let mut c = match b.back { Some(c) => c, None => (b.x, b.z, b.yaw, 3.9, b.y) };
    if ((c.0 - b.x).powi(2) + (c.1 - b.z).powi(2)).sqrt() > 9.0 { c = (b.x, b.z, b.yaw, 3.9, b.y); }
    c.0 = damp(c.0, b.x, 9.0, dt);
    c.1 = damp(c.1, b.z, 9.0, dt);
    c.4 = damp(c.4, b.y, 7.0, dt);
    c.2 += angle_to(c.2, b.yaw) * (1.0 - (-dt * (2.2 + v * 0.28)).exp());
    let a = c.2 + look;
    let (sx, sz) = (a.sin(), -a.cos());
    let (tx, tz) = (c.0 - sx * 3.9, c.1 - sz * 3.9);
    let (mut dx, mut dz) = (tx - b.x, tz - b.z);
    let far = ((dx * dx + dz * dz)).sqrt().max(1e-6);
    dx /= far; dz /= far;
    let free = room(s, b.x, b.z, dx, dz, far);
    let d = damp(c.3, free, if free < c.3 { 14.0 } else { 2.4 }, dt).min(free);
    c.3 = d;
    b.back = Some(c);
    let (x, z) = (b.x + dx * d, b.z + dz * d);
    let back = b.slope * look.cos();
    let mut y = c.4 + 2.15 - back * d * 0.8 - b.cam_pitch * 2.4 * clamp(d / 3.9, 0.3, 1.0) + (1.0 - clamp(d / 3.9, 0.0, 1.0)) * 0.35;
    if y < b.y + 0.4 { y = b.y + 0.4; }
    let yaw = ((b.x + sx * 2.6 - x)).atan2(-(b.z + sz * 2.6 - z));
    let fov = 58.0 + v * 0.5;
    ([x, y, z], yaw, -0.17 + back * 0.8 + b.cam_pitch, -b.lean * 0.1, fov)
}

/// room() of feel.js: how far back the camera can go before a wall is in the way.
pub fn room(s: &Streets, x: f32, z: f32, dx: f32, dz: f32, far: f32) -> f32 {
    if s.low.under() { let mut d = 0.5; while d < far { let mut p = [x + dx * d, z + dz * d]; if s.low.hold(&mut p, 0.35).is_some() { return (d - 0.3).max(0.3); } d += 0.3; } return far; }
    let mut d = 0.35;
    while d <= far {
        let (px, pz, mut shut) = (x + dx * d, z + dz * d, false);
        s.walls.near(px, pz, 0.34, |w| shut |= seg_dist(px, pz, [w[0], w[1]], [w[2], w[3]]).0 < 0.34);
        if shut { return (d - 0.2).max(0.3); }
        d += 0.15;
    }
    far
}

/** Rotate a vector by euler angles in YXZ order, as three.js applyEuler. */
fn rot_yxz(x: f32, y: f32, z: f32, p: f32, yaw: f32, r: f32) -> (f32, f32, f32) {
    // three.js Euler YXZ: R = Ry * Rx * Rz
    let (cp, sp) = (p.cos(), p.sin());
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let (cr, sr) = (r.cos(), r.sin());
    // Rz
    let (x1, y1) = (x * cr - y * sr, x * sr + y * cr);
    let z1 = z;
    // Rx
    let (x2, y2, z2) = (x1, y1 * cp - z1 * sp, y1 * sp + z1 * cp);
    // Ry
    (x2 * cy + z2 * sy, y2, -x2 * sy + z2 * cy)
}
