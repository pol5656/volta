// How people treat each other on the pavement, and how the player's body answers to what they do: a shoulder turned, a brush and an apology, a thank you, a look at what goes on. A part of the game (game.rs) of its own.
use super::act::wrap;
use super::*;
use crate::folk::Mood;
use crate::gait::{self, Going};
use crate::lang::of;
use crate::voices::{SORRY, THANKS};
use crate::world::hash;

/// What the game remembers about manners from one picture to the next.
#[derive(Default)] pub struct Manners { /** until the next brush, and the next thank you */ brush: f32, thank: f32, /** how long the player has stood still, and whether they stopped with somebody coming */ stood: f32, gave: f32, was: f32, yaw: f32, spent: bool }

impl Game {
    /// The player among the others. Runs after they have moved.
    pub fn manners(&mut self, dt: f32) {
        let foot = self.on_street() && self.follow().is_none() && self.act.fallen.is_none(); let m = &mut self.act.manners; m.brush -= dt; m.thank -= dt; m.gave -= dt; let v = self.me.v; let gain = (v - m.was) / dt.max(1e-3); let turn = wrap(self.me.yaw - m.yaw) / dt.max(1e-3); let stops = m.was > 0.6 && v < 0.45 || m.stood > 0.0 && m.stood < 0.4; m.stood = if v.abs() < 0.3 { m.stood + dt } else { 0.0 }; m.was = v; m.yaw = self.me.yaw;
        let o = &mut self.act.own; o.reel.step(dt); let air = self.me.h > 0.03; let on = o.steps.on; let steep = o.steep; let sits = o.sits.is_some(); let want = if air { 0.0 } else { (gain * 0.030).clamp(-0.20, 0.17) + gait::climb_lean(steep) * on + if v > 3.0 { 0.05 } else { 0.0 } }; o.pitch = damp(o.pitch, want, 7.0, dt); o.shuffle = damp(o.shuffle, if v.abs() < 0.4 && !sits && !air { gait::shuffle(turn) } else { 0.0 }, 9.0, dt);
        if o.shuffle > 0.04 && v.abs() < 0.4 { self.me.phase = (self.me.phase + dt * (0.7 + turn.abs().min(4.0) * 0.2)).rem_euclid(1.0); } o.down = if sits { (o.down + dt * 2.1).min(1.0) } else { (o.down - dt * 3.4).max(0.0) }; if sits { o.seat = o.sits; }
        // out of breath: the chest goes, and whoever stops then leans on their knees
        let tired = 1.0 - self.act.breath; let o = &mut self.act.own; o.pant = damp(o.pant, ((tired - 0.35) / 0.5).clamp(0.0, 1.0), 2.0, dt); if tired > 0.72 { self.act.manners.spent = true; } if self.act.manners.spent && self.act.manners.stood > 0.5 && !sits { self.act.manners.spent = false; if o.gest.is_none() { o.gest = Some(("winded", 0.0, 3.2)); } } if tired < 0.4 { self.act.manners.spent = false; } if v.abs() > 0.8 { if let Some(g) = o.gest.as_mut().filter(|g| g.0 == "winded") { g.2 = 0.0; } }
        // who comes past
        let mut pass = [0.0f32; 2]; let mut touch = None; let mut coming = false; let me = Going { at: [self.me.x, self.me.z], yaw: self.me.yaw, v, wide: 0.0 };
        if foot && !air && !sits { for (k, p) in self.folk.all.iter().enumerate() { if p.on != On::Street || p.held || (p.x - me.at[0]).abs() > 4.0 || (p.z - me.at[1]).abs() > 4.0 { continue; } let q = Going { at: [p.x, p.z], yaw: p.yaw, v: p.v, wide: 0.0 }; let d = (p.x - me.at[0]).hypot(p.z - me.at[1]); if let Some(m) = gait::meet(me, q) { if m.near > pass[1] { pass = [m.side, m.near]; } } if p.v > 0.3 && gait::meet(q, me).is_some_and(|m| m.aside != 0.0) { coming = true; } if d < 0.47 && touch.is_none_or(|t: (f32, usize)| d < t.0) { touch = Some((d, k)); } } }
        let o = &mut self.act.own; if pass[1] > 0.02 { o.pass[0] = if o.pass[1] < 0.12 { pass[0] } else { o.pass[0] }; } let near = if o.pass[0] == pass[0] { pass[1] } else { 0.0 }; o.pass[1] = damp(o.pass[1], near, 8.0, dt);
        if stops && coming { self.act.manners.gave = 3.0; }
        if let Some((_, k)) = touch.filter(|_| foot && v > 0.9) { self.brush(k); }
        // whoever was let through says so
        if self.act.manners.gave > 0.0 && self.act.manners.thank < 0.0 && v.abs() < 0.3 { let at = me.at; if let Some(id) = self.folk.all.iter().find(|p| p.on == On::Street && !p.held && p.mate == 1 << 31 && p.pass[1] > 0.10 && p.v > 0.3 && p.scare <= 0.0 && (p.x - at[0]).hypot(p.z - at[1]) < 1.6).map(|p| p.id) { let m = &mut self.act.manners; (m.thank, m.gave) = (14.0, 0.0); self.act.beckon(id, "thanks", 1.7); self.speak(id, of(&THANKS[(hash(id as i32, 81) * THANKS.len() as f32) as usize % THANKS.len()])); } }
    }
    /// Shoulder against shoulder: both stagger, and somebody says sorry. The faster, the harder.
    fn brush(&mut self, k: usize) {
        if self.act.manners.brush > 0.0 { return; } self.act.manners.brush = 1.6; let v = self.me.v; let hard = (v / 4.0).clamp(0.3, 1.0); let (x, z, yaw) = (self.me.x, self.me.z, self.me.yaw); let p = &mut self.folk.all[k]; if matches!(p.mood, Mood::Stage | Mood::Castle | Mood::Ring | Mood::Sit | Mood::Giant) { return; } let (hx, hz) = (yaw.sin(), -yaw.cos()); let (dx, dz) = (p.x - x, p.z - z); if dx * hx + dz * hz < -0.1 { return; } let side = if -dx * hz + dz * hx < 0.0 { -1.0 } else { 1.0 };
        p.push = [(hx * 0.5 - hz * side) * 1.9 * hard, (hz * 0.5 + hx * side) * 1.9 * hard]; if p.legs.is_empty() || p.v < 0.1 { p.face = Some([x, z]); } if v > 3.2 { p.wait(1.4); p.face = Some([x, z]); } let d = wrap(yaw - p.yaw); let id = p.id; self.act.reel(id, d.cos() * hard, (d.sin() + side * 0.6) * hard); self.act.own.reel.kick(-0.25 * hard, -side * 0.75 * hard); self.me.v *= 1.0 - 0.35 * hard; self.hear("flap", 0.25 + 0.3 * hard);
        let r = hash(id as i32, self.time as i32); self.speak(id, if v > 3.2 { of(&crate::voices::ANGRY[(r * 9.0) as usize % 9]) } else { of(&SORRY[(r * SORRY.len() as f32) as usize % SORRY.len()]) });
    }
    /// What somebody in the street does against the weather, if they mind it.
    pub fn against_weather(&self, p: &crate::folk::Person) -> Option<&'static str> {
        if matches!(p.mood, Mood::Stage | Mood::Castle | Mood::Ring | Mood::Giant | Mood::Sit | Mood::Sell | Mood::Dance | Mood::Pass) || p.scare > 0.0 { return None; } let id = p.id as i32; let h = hash(id, 76);
        if self.rain > 0.22 + 0.25 * h { return match gait::against_rain(id) { 1 => Some("brolly"), 2 if p.v > 0.1 => Some("cover"), 0 => None, _ => Some("huddle") }; }
        if self.hot && h < 0.34 && !matches!(p.legs.front(), Some(crate::folk::Leg::Walk(_)) if p.pal.is_some()) { let q = (self.time as f32 / 6.5 + h * 40.0).fract(); if q < 0.42 { return Some(if h < 0.17 { "fan" } else { "wipe" }); } } None
    }
    /// Umbrellas of those too far away to be bent joint by joint.
    pub fn umbrellas(&self, from: Vec3, v: &mut Vec<V>, i: &mut Vec<u32>) {
        if self.rain < 0.22 || self.deep.is_some() || self.streets.low.under() { return; } let eye = self.cam.pos; let f = self.cam.rot() * Vec3::NEG_Z; let close: HashSet<u32> = self.act.close.iter().copied().collect(); let mut n = 0;
        for p in &self.folk.all { if p.on != On::Street || p.held || close.contains(&p.id) || p.lift != 0.0 || (p.x - eye.x).abs() > 75.0 || (p.z - eye.z).abs() > 75.0 { continue; } let d = Vec3::new(p.x - eye.x, 0.0, p.z - eye.z); if d.length() > 75.0 || d.dot(f) < -2.0 || n > 70 || self.against_weather(p) != Some("brolly") { continue; } n += 1; let h = self.act.rigs.rigs[p.who].h / 1.75; let (s, c) = p.yaw.sin_cos(); let y = self.land.open(p.x, p.z) + self.streets.step(p.x, p.z); gait::umbrella(Vec3::new(p.x + (c * 0.17 + s * 0.30) * h, y + 1.36 * h, p.z + (s * 0.17 - c * 0.30) * h), p.yaw, p.id as i32, &mut crate::fest::Draw { v, i, from }); }
    }
    /// The ground under a foot of the player, wherever they are.
    pub fn footing(&self, x: f32, z: f32) -> f32 {
        match self.me.on { Where::Street => self.floor(x, z), Where::Room => { let y = self.feet(); match &self.visit.room { Some(r) => { let [u, w] = r.own(x, z); r.tread(u, w, self.visit.y).map_or(y, |h| h + r.at[1]) } None => y } } Where::Perch => { let y = self.feet(); self.visit.decks.as_ref().and_then(|d| d.floor(x, z, y)).unwrap_or(y) } Where::Under(st) => { let y = self.feet(); let up = self.floor(x, z); if self.streets.well(x, z).is_some() && (up - y).abs() < 0.8 { up } else { self.sites.at(st).and_then(|l| l.plan.tread([x, z], y)).unwrap_or(y) } } _ => self.feet() }
    }
}
