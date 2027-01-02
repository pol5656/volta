// The pigeon the player can be: how it flies, dives, lands and walks, what it sounds like from close by, and what people make of it. A part of the game (game.rs) of its own.
// After src/pigeon/flight.js: height is traded for speed, a bank makes the turn, and flapping pays for climbing. The mouse points where to go and the bird follows.
use super::act::wrap;
use super::*;
use crate::folk::Mood;
use crate::game::me::{Mode, Where};
use crate::lang::of;
use crate::sound::{Bus, Put};
use crate::t;
use crate::voices::{PIGEON, SHOO};
use crate::world::{hash, WATER};

/// As high as a pigeon goes: over the clouds, and well over Tibidabo.
pub const CEILING: f32 = 1250.0;
/// Its fastest, in a dive: 165 km/h.
const TOP: f32 = 46.0;
#[derive(Default)] pub struct Bird {
    pub p: Vec3, pub v: f32, pub yaw: f32, pub gamma: f32, pub bank: f32, pub flap: f32, pub beat: f32, pub sits: bool, pub over: f32, pub dive: bool, pub hurt: f32, pub brake: f32, walk: f32, back: f32, /** it sits in a tree */ bough: bool,
    /** where the mouse points, heading and climb, and whether it does */ aim: [f32; 2], aims: bool,
    /** how far the wings are folded, how hard it is pressed into a pull-out, and what is left of the last shock */ pub tuck: f32, pub load: f32, shock: f32, /** the wings are folded */ shut: bool, /** until the next wingbeat by hand, and how long it still pecks */ stroke: f32, peck: f32,
    /** whom it has bothered, until they forget; until somebody speaks up again; how many since it last sat down */ cross: Vec<(u32, f32)>, hush: f32, pub skims: u32 }

/// How fast the nose comes up or down, in radians a second.
fn pull(v: f32) -> f32 { ((26.0 + (v - 14.0).max(0.0) * 0.9) / v.max(4.0)).min(3.4) }
/// The height it takes to come out of a dive.
pub fn room(v: f32, gamma: f32) -> f32 { 1.2 + 1.2 * v / pull(v) * (1.0 - gamma.cos()) + v * (-gamma.sin()).max(0.0) * 0.24 }

impl Game {
    pub fn turn_bird(&mut self) {
        if self.mode == Mode::Fly { self.land_bird(); return; } if self.deep.is_some() || self.mode == Mode::Foot && self.me.on != Where::Street { self.say(t!("No sky down here"), "", 2.0); return; }
        let [x, z] = self.body(); let yaw = self.heading(); if self.mode == Mode::Ride { self.step_off(); } self.bird = Bird { p: Vec3::new(x, self.floor(x, z) + 2.2, z), v: 7.0, yaw, gamma: 0.5, back: 1.8, aim: [yaw, 0.0], ..Default::default() }; self.mode = Mode::Fly; self.look = 0.0; self.fade = 0.5; self.hear("wings", 0.7); self.say(t!("You are a pigeon"), t!("The mouse or A D steer, W flaps, Space climbs, Shift dives, S brakes and lands. E drops a gift, Tab turns you back."), 8.0);
    }
    /// Puts it somewhere, for a check: in the air or on its feet.
    pub fn put_bird(&mut self, at: [f32; 2], y: f32, yaw: f32, sits: bool) { self.bird = Bird { p: Vec3::new(at[0], y, at[1]), v: if sits { 0.0 } else { 13.0 }, yaw, sits, back: 1.2, aim: [yaw, 0.0], ..Default::default() }; self.watch_yaw = yaw; self.look = 0.0; self.at = at; }
    pub fn land_bird(&mut self) { let p = self.bird.p; if self.streets.surface(p.x, p.z) < 0 || p.y - self.floor(p.x, p.z) > 3.0 { let (x, z) = (p.x, p.z); let Some(n) = self.streets.net.nearest(x, z, 90.0, 9) else { self.say(t!("Find a street first"), "", 2.0); return }; let k = self.streets.net.w[n.e as usize] / 2.0 + 1.5; self.me.x = n.at.x - n.at.dz * k; self.me.z = n.at.z + n.at.dx * k; } else { (self.me.x, self.me.z) = (p.x, p.z); } self.me.yaw = self.bird.yaw; self.me.on = Where::Street; self.me.v = 0.0; self.me.h = 0.0; self.mode = Mode::Foot; self.fade = 0.6; self.look = 0.0; }
    /// The top of whatever stands at a spot: the land, or the roof the city was built with.
    pub fn top_at(&self, x: f32, z: f32) -> f32 { let g = self.floor(x, z); self.roofs.get(&((x / 8.0).floor() as i32, (z / 8.0).floor() as i32)).map_or(g, |l| l.iter().filter(|r| inside(&r.1, x, z)).map(|r| r.0).fold(g, f32::max)) }
    /// The mouse, for whoever flies. False on the ground, where it looks round.
    pub fn point_bird(&mut self, dx: f32, dy: f32) -> bool { let b = &mut self.bird; if b.sits { return false; } if !b.aims { b.aims = true; b.aim = [b.yaw, b.gamma.clamp(-0.5, 0.5)]; } b.aim = [b.yaw + wrap(b.aim[0] + dx * 0.0034 - b.yaw).clamp(-1.7, 1.7), (b.aim[1] - dy * 0.0030).clamp(-1.25, 0.95)]; true }
    /// E or the mouse button: a gift from the air, a peck on the ground.
    pub fn bird_act(&mut self) { let b = &mut self.bird; if b.sits { b.peck = 0.7; self.hear("coo", 0.5); return; } let f = Vec3::new(b.yaw.sin(), 0.0, -b.yaw.cos()) * b.gamma.cos() + Vec3::Y * b.gamma.sin(); let g = (b.p - Vec3::Y * 0.1, f * b.v * 0.8 - Vec3::Y); self.gifts.push(g); self.hear("plop", 0.5); }

    // ---------- flight
    pub fn fly(&mut self, dt: f32, i: &Input) {
        let side = (i.right as i32 - i.left as i32) as f32; let floor = { let p = self.bird.p; self.top_at(p.x, p.z).max(WATER) }; let mut b = std::mem::take(&mut self.bird); b.over = b.p.y - floor; b.hurt = (b.hurt - dt).max(0.0); b.shock = damp(b.shock, 0.0, 5.0, dt); b.stroke -= dt; b.peck = (b.peck - dt).max(0.0); let still = self.act.still > 1.2;
        if b.sits { self.strut(&mut b, dt, i, side); }
        else {
            let v = b.v; b.dive = i.sprint && !i.brake; let up = i.lift && !b.dive; let go = i.go && !b.dive; b.brake = damp(b.brake, i.brake as i32 as f32, 9.0, dt);
            // whoever only uses the keys gets level flight back when they let go
            if still && (up || b.dive || i.brake || side != 0.0) { b.aims = false; }
            // where the nose wants to be
            let mut want = if b.aims { b.aim[1] } else if go { 0.02 } else if v > 10.0 { -0.03 } else { -0.075 }; if up { want = want.max(if v > 13.0 { 0.85 } else { 0.68 * ((v - 3.0) / 4.0).clamp(0.5, 1.0) }); } else if want > 0.0 { /* without the speed or the work for it, it cannot climb */ want *= ((v - if go { 3.5 } else { 5.0 }) / 4.0).clamp(0.0, 1.0); } if b.dive { want = want.min(-1.28); } if i.brake { want = -0.14 - 0.3 * ((5.0 - v) / 3.0).clamp(0.0, 1.0) - 0.70 * ((b.over - 0.7) / 3.0).clamp(0.0, 1.0); }
            { let top = CEILING - b.p.y; if top < 40.0 { want = want.min((top / 40.0).clamp(-0.1, 0.6)); } }
            // it comes out of a dive by itself, over whatever it is about to be above
            let (hx, hz) = (b.yaw.sin(), -b.yaw.cos()); let over = { let r = v * b.gamma.cos() * 0.4; let t = self.top_at(b.p.x + hx * r, b.p.z + hz * r); if t < b.p.y { b.over.min(b.p.y - t) } else { b.over } }; let deep = room(v, b.gamma); let low = if b.dive { 1.5 } else { 0.9 }; if (!i.brake || v > 9.0) && over < deep + low && want < 0.0 { want = bike::lerp(0.06, want, ((over - low) / deep).clamp(0.0, 1.0)); }
            // the wings fold for the fall, and open with a clap against the wind
            let fold = b.dive && want < if b.shut { -0.25 } else { -0.6 }; if fold && !b.shut { self.hear("tuck", 0.55); b.stroke = 0.0; } if b.shut && !fold && v > 15.0 { let k = ((v - 15.0) / 25.0).clamp(0.0, 1.0); self.hear("unfurl", 0.35 + 0.45 * k); b.shock = 0.4 + 0.6 * k; } b.shut = fold; b.tuck = damp(b.tuck, fold as i32 as f32, if fold { 7.0 } else { 11.0 }, dt);
            let was = b.gamma; let most = if b.dive && want < b.gamma { pull(v).max(2.4) } else { pull(v) }; b.gamma += ((want - b.gamma) * 5.5).clamp(-most, most) * dt; b.load = damp(b.load, ((b.gamma - was) / dt * v / 30.0).clamp(0.0, 1.0), 8.0, dt);
            // the turn: towards the mouse, or as tight as the keys say
            let e = wrap(b.aim[0] - b.yaw); let bank = if side != 0.0 || !b.aims { side * 1.12 } else { (e * 1.9 * (v / 9.0).clamp(0.7, 3.0)).clamp(-1.2, 1.2) }; b.bank = damp(b.bank, bank, if bank != 0.0 { 6.0 } else { 4.2 }, dt); b.yaw += 9.81 * b.bank.clamp(-1.22, 1.22).tan() / v.max(4.2) * 1.12 * dt; if side != 0.0 || !b.aims { b.aim[0] = b.yaw; }
            // a beat of the wings by hand is a push of its own
            if up && b.stroke <= 0.0 { b.stroke = 0.27; if b.v < 15.0 { b.v += if i.hop { 1.5 } else { 0.25 }; } if i.hop { b.gamma += 0.10; } b.beat = b.beat.floor() + 1.0; self.hear("wingbeat", if i.hop { 0.62 } else { 0.42 }); }
            let (v, s) = (b.v, b.gamma.sin()); let drag = (0.0042 + 0.012 * b.brake) * v * v * (1.0 - 0.12 * b.tuck) + 24.0 / (v * v).max(16.0) * (1.0 - b.tuck) + (v - 25.0).max(0.0) * 0.30 * (1.0 - b.tuck) + b.brake * (3.0 + (v - 6.5).max(0.0) * 2.0) + b.bank.abs().powi(3) * 0.5;
            let push = if fold { /* the last strokes before they fold */ 6.0 * ((30.0 - v) / 8.0).clamp(0.0, 1.0) } else if up { (9.81 * s.max(0.0) + 4.6) * ((10.8 - v) / 2.4).clamp(0.0, 1.0) } else if go { 9.81 * s.max(0.0) * ((13.0 - v) / 3.0).clamp(0.0, 1.0) + 7.0 * ((17.5 - v) / 2.5).clamp(0.0, 1.0) } else if v < 6.2 && !i.brake { 5.0 * ((7.4 - v) / 2.0).clamp(0.0, 1.0) } else { 0.0 }; b.v = (v + (-9.81 * s - drag + push) * dt).clamp(if i.brake { 2.6 } else { 3.4 }, TOP);
            let work = (up || go && v < 19.0 || b.v < 6.4) && !b.dive; let was = b.beat; b.flap = damp(b.flap, work as i32 as f32, 9.0, dt); if b.flap > 0.3 { b.beat += dt * if up { 3.7 } else if b.v < 6.0 { 7.6 } else { 5.6 }; if was.floor() != b.beat.floor() && !up { self.hear("wingbeat", if b.v < 6.0 { 0.30 } else { 0.20 }); } }
            let c = b.gamma.cos(); let n = ((b.v * dt / 0.14).ceil() as usize).max(1); let step = dt / n as f32; let trees = if b.over < 40.0 { self.trees_about(b.p.x, b.p.z, 13.0) } else { Vec::new() };
            // a bough to sit on: whoever brakes by a tree glides to the nearest one ahead
            if i.brake && b.hurt == 0.0 && b.v < 13.0 && b.over > 1.2 && !trees.is_empty() { let f = Vec3::new(b.yaw.sin() * c, s, -b.yaw.cos() * c); if let Some(h) = self.hold_at(b.p + f * 1.3, 2.3) { let to = h + Vec3::Y * 0.105 - b.p; let d = to.length(); if d < 0.3 || to.dot(f) > 0.0 {
                if d < 0.3 { self.alight(&mut b, h + Vec3::Y * 0.105, true); } else { b.v = damp(b.v, (d * 3.5).clamp(2.6, 8.0), 7.0, dt); b.p += to / d * (b.v * dt).min(d); b.yaw += wrap(to.x.atan2(-to.z) - b.yaw) * (1.0 - (-6.0 * dt).exp()); b.gamma = damp(b.gamma, (to.y / d).asin().clamp(-0.6, 0.5), 8.0, dt); }
                self.behind(&mut b, dt); self.bird = b; return;
            } } }
            for _ in 0..n { let q = b.p + Vec3::new(b.yaw.sin() * c, s, -b.yaw.cos() * c) * b.v * step; let top = self.top_at(q.x, q.z).max(WATER);
                if b.hurt == 0.0 && !trees.is_empty() && q.y > top + 0.12 && self.wood_at(&trees, q) { // into a trunk or a bough: it takes hold if it is slow, and is thrown aside if it is not
                    if b.v < 9.0 { if let Some(h) = self.hold_at(q, 1.1) { self.alight(&mut b, h + Vec3::Y * 0.105, true); break; } }
                    { let hard = b.v > 11.0; b.hurt = 0.7; self.hear("crash", if hard { 0.4 } else { 0.2 }); self.hear("wings", 0.5); if hard { self.jolt = 0.7; b.shock = 1.0; } b.v *= if hard { 0.4 } else { 0.7 }; }
                    let side = |k: f32| !self.wood_at(&trees, b.p + Vec3::new((b.yaw + k).sin(), 0.0, -(b.yaw + k).cos()) * 0.45); let k = if side(0.7) { 0.35 } else if side(-0.7) { -0.35 } else { 2.2 }; b.yaw += k; b.aim[0] = b.yaw; b.v = b.v.max(4.2); break;
                }
                if q.y < top + 0.12 {
                if q.y > top - 0.9 || b.p.y >= top { // from above
                    if (i.brake || b.v < 5.5) && b.v < 9.0 { if top <= WATER + 0.05 { b.gamma = 0.4; b.p.y = top + 0.3; break; } self.alight(&mut b, Vec3::new(q.x, top + 0.105, q.z), false); break; } b.gamma = b.gamma.max(0.12); b.p = Vec3::new(q.x, top + 0.14, q.z);
                } else { // against a wall: along it, and with a bump if it was fast
                    let y = b.yaw; let l = self.top_at(b.p.x + (y - 0.9).sin(), b.p.z - (y - 0.9).cos()); let r = self.top_at(b.p.x + (y + 0.9).sin(), b.p.z - (y + 0.9).cos()); if b.v > 11.0 && b.hurt == 0.0 { b.hurt = 1.2; self.hear("crash", 0.4); self.hear("wings", 0.5); self.jolt = 1.0; b.shock = 1.0; b.v *= 0.35; } b.v = (b.v * 0.97).max(3.4); let k = if l < r { -1.0 } else { 1.0 } * 0.12; b.yaw += k; b.aim[0] = b.yaw + k; b.gamma = b.gamma.max(0.25);
                } break; } b.p = q; }
        }
        if b.over > 60.0 { self.done("climb"); } if b.dive && b.v > 24.0 { self.done("dive"); } if !b.sits && b.over < 14.0 { let p = b.p; if let Some(m) = self.marks.iter().find(|m| m.id == "arc_de_triomf") { if (m.at[0] - p.x).hypot(m.at[2] - p.z) < 4.5 { self.done("arc"); } } }
        self.behind(&mut b, dt); self.bird = b;
    }
    /// It comes down on its feet.
    fn alight(&mut self, b: &mut Bird, p: Vec3, bough: bool) { self.hear("alight", 0.45); self.done_if(p.y - self.floor(p.x, p.z) > 6.0, "perch"); let (yaw, back, cross, hush) = (b.yaw, b.back, std::mem::take(&mut b.cross), b.hush); *b = Bird { p, yaw, back, cross, hush, sits: true, bough, ..Default::default() }; self.look = 0.0; }
    /// On its feet: it walks where one looks, trots with Shift, and Space takes off.
    fn strut(&mut self, b: &mut Bird, dt: f32, i: &Input, side: f32) {
        b.yaw += side * 2.8 * dt; if i.go { let d = self.look * (1.0 - (-dt * 5.0).exp()); b.yaw += d; self.look -= d; } b.walk = damp(b.walk, if !i.go || b.peck > 0.0 { 0.0 } else if i.sprint { 1.5 } else { 0.6 }, 9.0, dt); let s = [b.p.x + b.yaw.sin() * b.walk * dt, b.p.z - b.yaw.cos() * b.walk * dt]; let y = self.top_at(s[0], s[1]) + 0.105; let was = (b.beat * 2.0).floor(); b.beat += b.walk * dt * 4.4; if b.walk > 0.1 && was != (b.beat * 2.0).floor() { self.hear("claw", 0.16 + 0.05 * b.walk); }
        let mut off = false; if b.bough { /* there is nowhere to walk to */ b.walk = 0.0; } else if (y - b.p.y).abs() < 0.5 { b.p = Vec3::new(s[0], y, s[1]); } else if b.walk > 0.1 && y < b.p.y { /* over the edge of a roof */ off = true; b.v = 5.0; b.gamma = -0.1; }
        if i.hop || i.lift { off = true; b.v = 6.5; b.gamma = 0.75; self.hear("wings", 0.8); } if off { b.sits = false; b.bough = false; if b.hurt == 0.0 { b.hurt = 0.6; } b.peck = 0.0; b.stroke = 0.3; b.aim = [b.yaw, 0.0]; b.aims = false; }
    }
    /// The camera: behind and a little above, or the bird's own eyes. It looks ahead into a turn, drops back and opens up with speed, and shakes when the air does.
    fn behind(&mut self, b: &mut Bird, dt: f32) {
        let (v, t) = (b.v, self.time as f32); let lead = if b.sits || !b.aims { [0.0; 2] } else { [wrap(b.aim[0] - b.yaw) * 0.40, (b.aim[1] - b.gamma) * 0.25] }; let pitch = self.bike.cam_pitch; let y = b.yaw + self.look + lead[0]; self.watch_yaw += bike::angle_to(self.watch_yaw, y) * (1.0 - (-dt * if b.sits { 5.0 } else { 7.0 }).exp()); self.fov = damp(self.fov, 62.0 + v * 0.62, if v * 0.62 + 62.0 > self.fov { 4.0 } else { 2.2 }, dt); self.deep = None;
        let shake = ((v - 24.0) / 22.0).clamp(0.0, 1.0).powi(2) * 0.006 + b.load * 0.004 + b.shock * 0.014; let sway = |f: f32, k: f32| ((t * f).sin() + (t * f * 1.73 + k).sin()) * shake; let (sy, sp, sr) = (sway(41.0, 1.0), sway(47.0, 2.0), sway(33.0, 3.0) * 1.5); let round = self.look.cos(); let g = if b.sits { -0.18 } else { (b.gamma * (0.55 + 0.27 * b.tuck) + lead[1]) * round - 0.12 * (1.0 - b.tuck) };
        if self.bike.view == 1 { let lag = self.watch_yaw; let far = if b.sits { 1.1 } else { 1.02 + v * 0.011 + b.shock * 0.15 }; let e = (g + pitch).clamp(-1.45, 1.3); let f = Vec3::new(lag.sin() * e.cos(), e.sin(), -lag.cos() * e.cos()); /* over its back, whichever way it heads */ let up = Vec3::new(-lag.sin() * e.sin(), e.cos(), lag.cos() * e.sin()) * 0.30; let mut d = far; while d > 0.35 { let q = b.p - f * d + up; if q.y > self.top_at(q.x, q.z) + 0.1 { break; } d -= 0.12; } b.back = damp(b.back, d, if d < b.back { 16.0 } else { 3.0 }, dt).min(d); let q = b.p - f * b.back + up; self.cam = Camera { pos: q, yaw: lag + sy, pitch: e + sp, roll: -b.bank * 0.30 * round + sr, fov: self.fov }; } else { self.cam = Camera { pos: b.p + Vec3::new(y.sin() * 0.16, 0.08, -y.cos() * 0.16), yaw: y + sy, pitch: if b.sits { 0.0 } else { (b.gamma * 0.85 + lead[1]) * round } + pitch + sp, roll: -b.bank * 0.6 * round + sr, fov: self.fov + 10.0 }; }
    }
    pub fn draw_bird(&self, view: &View, crowd: &mut Crowd, eye: Vec3) { if self.bike.view == 0 && self.film.is_none() { return; } let b = &self.bird; let m = &self.bird_mesh; let k = if b.sits { if b.peck > 0.0 && (b.peck * 5.7).fract() < 0.55 && m.len() > 19 { 19 } else { 11 + (b.beat.fract() * 8.0) as usize % 8 } } else if b.tuck > 0.45 { 9 } else if b.brake > 0.5 { 10 } else if b.flap > 0.3 { (b.beat.fract() * 8.0) as usize % 8 } else { 8 }; if view.ball(b.p - eye, 0.8) { let i = Inst { pos: b.p.to_array(), yaw: b.yaw, sx: 1.0, sy: 1.0, tint: !0, phase: 10.0 + b.gamma.clamp(-1.0, 1.0).tan() * 0.9 }; crowd.seen[0][m[k]].push(i); crowd.seen[1][m[k]].push(i); } }
    pub fn drop_gifts(&mut self, dt: f32) { let mut g = std::mem::take(&mut self.gifts); g.retain_mut(|(p, v)| { v.y -= 9.81 * dt; *p += *v * dt; if p.y > self.top_at(p.x, p.z) { return true; } let hit = self.folk.all.iter().find(|q| q.on == crate::folk::On::Street && (q.x - p.x).hypot(q.z - p.z) < 0.9).map(|q| (q.id, q.name.clone())); self.splat(*p, hit.as_ref().map(|q| q.0)); let rambla = self.streets.net.street_name(p.x, p.z).0.contains("Rambla"); if let Some((_, n)) = hit { self.say(t!("Right on {}", n), t!("They will have to go home and change."), 4.0); self.done("hat"); } if rambla { self.done("drop"); } false }); self.gifts = g; }
    /// What is left of a gift: a smack, and somebody who wipes it off and has something to say.
    fn splat(&mut self, p: Vec3, who: Option<u32>) { let (_, q) = self.ears.from(p.x, p.z, 9.0, 120.0); if let Some(s) = &mut self.sound { s.shot("splat", Put { gain: q.gain * 0.6, ..q }, 0.0, Bus::Town); } let Some(id) = who else { return }; if let Some(q) = self.folk.all.iter_mut().find(|q| q.id == id) { q.wait(3.0); } self.act.reel(id, 0.25, 0.0); self.act.beckon(id, "wipe", 2.6); self.bird.hush = 1.5; self.speak(id, of(&crate::voices::ANGRY[(hash(id as i32, self.time as i32) * 9.0) as usize % 9])); }

    // ---------- what people make of it
    /// The pigeon when it walks about among their feet.
    pub fn underfoot(&self) -> Option<[f32; 2]> { let b = &self.bird; (self.mode == Mode::Fly && b.sits && self.film.is_none() && self.follow().is_none() && b.p.y - self.floor(b.p.x, b.p.z) < 0.5).then_some([b.p.x, b.p.z]) }
    /// Whoever it flies past too closely ducks, lurches aside, waves it off and says so; whoever finds it at their feet goes round it, and some mind that too. Runs after the people have moved.
    pub fn bother(&mut self, dt: f32) {
        if self.mode != Mode::Fly || self.film.is_some() || self.follow().is_some() { return; } let b = &mut self.bird; b.hush -= dt; b.cross.retain_mut(|c| { c.1 -= dt; c.1 > 0.0 }); let (p, v, yaw, sits) = (b.p, b.v, b.yaw, b.sits); if sits { b.skims = 0; } else if b.over > 30.0 { return; } let (fx, fz) = (yaw.sin(), -yaw.cos());
        if sits { let Some(at) = self.underfoot() else { return }; if self.bird.hush > 0.0 { return; } let near = self.folk.all.iter().find(|q| q.on == On::Street && !q.held && q.v > 0.3 && q.scare <= 0.0 && (q.x - at[0]).hypot(q.z - at[1]) < 1.3 && !self.bird.cross.iter().any(|c| c.0 == q.id)).map(|q| q.id); if let Some(id) = near { self.bird.cross.push((id, 25.0)); if hash(id as i32, 91) < 0.35 { self.bird.hush = 5.0; self.act.beckon(id, "shoo", 1.2); self.speak(id, of(&SHOO[(hash(id as i32, 92) * SHOO.len() as f32) as usize % SHOO.len()])); } } return; }
        let reach = (1.35 + v * 0.03).min(2.7); let mut hits: Vec<(usize, f32, f32)> = Vec::new();
        for (k, q) in self.folk.all.iter().enumerate() { let (dx, dz) = (q.x - p.x, q.z - p.z); if dx.abs() > reach || dz.abs() > reach || q.on != On::Street || q.held || matches!(q.mood, Mood::Stage | Mood::Castle | Mood::Ring | Mood::Giant) { continue; } let d = dx.hypot(dz); let up = p.y - self.floor(q.x, q.z) - q.lift.max(0.0); if d > reach || !(0.3..1.9 + reach * 0.55).contains(&up) || dx * fx + dz * fz < -0.8 || self.bird.cross.iter().any(|c| c.0 == q.id) { continue; } hits.push((k, d, -dx * fz + dz * fx)); }
        for (k, d, right) in hits { let hard = ((v / 20.0).clamp(0.3, 1.2) * (1.25 - d / reach * 0.6)).min(1.3); let s = if right < 0.0 { -1.0 } else { 1.0 }; let st = &self.streets; let q = &mut self.folk.all[k]; let id = q.id; let h = |j| hash(id as i32, j); let seat = q.mood == Mood::Sit;
            /* whoever walks with somebody goes where they go */ let led = q.pal.is_some(); if !seat { let go = [(-fz * s * 1.0 + fx * 0.25) * (1.0 + 1.7 * hard), (fx * s * 1.0 + fz * 0.25) * (1.0 + 1.7 * hard)]; /* nobody jumps in front of a car */ if st.surface(q.x, q.z) == 0 || st.surface(q.x + go[0] * 0.5, q.z + go[1] * 0.5) != 0 { if !led { q.push = go; } } if !led { q.wait(0.9 + 0.9 * h(93)); q.face = Some([p.x + fx * 9.0, p.z + fz * 9.0]); } if !led && hard > 1.0 && h(94) < 0.22 { q.scare = q.scare.max(1.3); } let (g, t) = if h(95) < 0.45 { ("duck", 0.9 + 0.5 * hard) } else { ("shoo", 1.5) }; self.act.beckon(id, g, t); }
            let y = wrap(yaw - self.folk.all[k].yaw); self.act.reel(id, y.cos() * 0.5 * hard, (y.sin() * 0.5 + s * y.cos() * 0.45) * hard); self.bird.cross.push((id, 6.0 + 5.0 * h(96))); self.bird.skims += 1; if let Some(d) = &mut self.sound { d.shot("flyby", Put::at(0.16 + 0.34 * hard).rate(0.85 + 0.3 * hard).pan(s * 0.7).send(0.2), 0.0, Bus::Town); }
            if self.bird.hush <= 0.0 && h(97) < 0.8 { self.bird.hush = 0.9; let n = self.bird.skims as i32; self.speak(id, of(&PIGEON[(hash(id as i32, 98 + n) * PIGEON.len() as f32) as usize % PIGEON.len()])); } }
        if self.bird.skims >= 10 { self.done("skim"); }
    }
}
fn inside(r: &[[f32; 2]], x: f32, z: f32) -> bool { let mut c = false; let mut j = r.len() - 1; for i in 0..r.len() { if (r[i][1] > z) != (r[j][1] > z) && x < (r[j][0] - r[i][0]) * (z - r[i][1]) / (r[j][1] - r[i][1]) + r[i][0] { c = !c; } j = i; } c }

#[cfg(test)] mod tests { use super::*;
    /// A dive from any speed ends above the street if the nose is brought up in time.
    #[test] fn there_is_room_to_pull_out() { for v in [12.0f32, 20.0, 30.0, TOP] { let (mut y, mut g) = (room(v, -1.28), -1.28f32); let dt = 1.0 / 60.0; for _ in 0..600 { g += ((0.06 - g) * 5.5).clamp(-pull(v), pull(v)) * dt; y += v * g.sin() * dt; assert!(y > 0.0, "{v} m/s ends in the ground"); } } } }
