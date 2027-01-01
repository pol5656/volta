// What the player hears: looks round the town each frame and tells the mixing desk (sound.rs) what sounds, how far, on which side and what stands in the way; and chooses the music. After src/sound/ears.js.
use super::go::Bird;
use super::me::{Mode, Where};
use super::Game;
use crate::bike;
use crate::folk::{on, On};
use crate::life::KINDS;
use crate::score;
use crate::sound::{Bus, Ear, Put, Space, Throat};
use crate::transit::{Run, BUS, TRAM};
use crate::world::hash;
use crate::t;
use glam::Vec3;
use std::collections::HashMap;
use winit::keyboard::KeyCode;

fn clamp(v: f32, a: f32, b: f32) -> f32 { v.max(a).min(b) }
fn damp(a: f32, b: f32, k: f32, dt: f32) -> f32 { a + (b - a) * (1.0 - (-k * dt).exp()) }

/// An engine: its loop, loudness, how many times faster it turns flat out, how loud its tyres are.
struct Engine { name: &'static str, run: Option<&'static str>, g: f32, hi: f32, roll: f32, /** electric, or legs: the pitch follows the wheels */ ev: bool, /** one gear, a belt: flat out at this speed */ belt: f32, /** stops its engine at the lights */ cut: bool, /** brakes with air */ air: bool }
const fn e(name: &'static str, run: Option<&'static str>, g: f32, hi: f32, roll: f32) -> Engine { Engine { name, run, g, hi, roll, ev: false, belt: 0.0, cut: false, air: false } }
const PETROL: Engine = Engine { cut: true, ..e("petrol", Some("petrolRun"), 0.48, 3.0, 0.36) }; const ELECTRIC: Engine = Engine { ev: true, ..e("motorwhine", None, 0.13, 2.6, 0.38) }; const VAN: Engine = e("van", Some("vanRun"), 0.75, 2.7, 0.40);
const SCOOTER: Engine = Engine { belt: 11.0, ..e("scooter", Some("scooterRun"), 0.62, 3.3, 0.10) }; const RASP: Engine = Engine { belt: 10.0, ..e("twostroke", Some("twostrokeRun"), 0.5, 3.0, 0.08) }; const LEGS: Engine = Engine { ev: true, ..e("chain", None, 0.10, 1.5, 0.08) }; const COACH: Engine = Engine { air: true, cut: true, ..e("bus", Some("busRun"), 0.75, 2.5, 0.55) };
/// How many times faster an engine turns in its second loop (RUN in cook.js).
const RUN: f32 = 2.1;
fn engine(kind: usize, id: u32) -> &'static Engine { match KINDS[kind].id { "taxi_bcn" | "car_electric" => &ELECTRIC, "white_van" | "van_white_bcn" => &VAN, "moto_scooter" => if hash(id as i32, 9) < 0.17 { &RASP } else { &SCOOTER }, "cyclist" => &LEGS, "tmb_bus" => &COACH, _ => if hash(id as i32, 3) < 0.3 { &ELECTRIC } else { &PETROL } } }

/// What is remembered of one engine from frame to frame.
#[derive(Clone, Default)] struct Motor { gear: usize, dip: f32, rev: f32, pv: f32, acc: f32, still: f32, far: Option<f32>, close: f32, shut: f32, want: f32, seen: bool }

/// A station: its place on the dial, its name, and what it sends round and round. "ad": the next advertisement.
struct Station { fm: &'static str, name: &'static str, plays: &'static [&'static str] }
const DIAL: [Station; 8] = [
    Station { fm: "88.5", name: "Ràdio Brisa", plays: &["roller-fever", "dj-brisa", "born-to-boogie"] },
    Station { fm: "91.3", name: "Ràdio Ciutat", plays: &["ciutat-gracia", "ciutat-boira", "ad", "ciutat-rondes", "ciutat-tren", "ad", "ciutat-ebre", "ciutat-mercat"] },
    Station { fm: "93.8", name: "Palau Clàssic", plays: &["dj-palau", "bach4", "bach5", "bach6"] },
    Station { fm: "96.2", name: "Nit Elèctrica", plays: &["night-driving", "dj-nit", "dancing", "ad"] },
    Station { fm: "98.4", name: "Itnig Podcast", plays: &["itnig"] },
    Station { fm: "100.8", name: "Gol 90", plays: &["gol-inici", "gol-contra", "gol-empat", "ad", "gol-fora-de-joc", "gol-penal", "gol-final"] },
    Station { fm: "104.7", name: "Moll Vell", plays: &["1-jazz", "dj-moll", "oriental-bossa", "ad"] },
    Station { fm: "107.1", name: "Garatge", plays: &["punk", "dj-garatge", "grunge", "ad"] },
];
struct Track { file: String, title: String, artist: String, secs: f64 }
/// The stations never stop: whoever tunes in comes in halfway, and what was missed is missed.
#[derive(Default)] pub struct Radio { tracks: HashMap<String, Track>, ads: Vec<String>, pub at: usize, pub off: bool, hiss: f32, /** what is on, and since which second */ on: Option<(String, f64)>, skip: [f64; 8] }
impl Radio {
    fn load(dir: &str) -> Radio { let mut r = Radio { hiss: 0.0, ..Default::default() }; for f in ["music", "talk"] { let v: serde_json::Value = std::fs::read(format!("{dir}/radio/{f}/index.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); for (k, q) in v.as_object().into_iter().flatten() { let s = |n: &str| q[n].as_str().unwrap_or("").to_string(); r.tracks.insert(k.clone(), Track { file: format!("radio/{}", s("file")), title: s("title"), artist: s("artist"), secs: q["seconds"].as_f64().unwrap_or(30.0) }); } } r.tracks.insert("itnig".into(), Track { file: "radio/itnig.mp3".into(), title: "Itnig Podcast".into(), artist: String::new(), secs: 300.0 }); r.ads = r.tracks.keys().filter(|k| k.starts_with("ad-")).cloned().collect(); r.ads.sort(); r }
    /// What a station plays at a moment, and how far into it.
    fn playing(&self, k: usize, t: f64) -> Option<(String, f64)> {
        let s = &DIAL[k]; if self.ads.is_empty() { return None; } let mut t = t + self.skip[k] + 41.0 * k as f64; let round = 900.0; let mut turn = (t / round).floor(); t -= turn * round; turn = turn.rem_euclid(1e6); // the programme starts over every quarter of an hour
        let mut n = 0; loop { for p in s.plays { let id = if *p == "ad" { n += 1; self.ads[(hash(turn as i32 * 31 + n, k as i32 + 5) * self.ads.len() as f32) as usize % self.ads.len()].clone() } else { p.to_string() }; let secs = self.tracks.get(&id)?.secs; if t < secs { return Some((id, t)); } t -= secs; } }
    }
}
/// What plays when nobody asks for music: the band of score.rs, a rest in which only the town is heard, and now and then one of the pieces.
#[derive(Default)] struct Programme { left: f32, what: u8, n: usize, piece: usize }

#[derive(Default)]
pub struct Ears {
    t: f32, scan: f32, n: i32, motors: HashMap<u64, Motor>, tread: HashMap<u32, u8>, due: HashMap<&'static str, f32>, /** walls: how far left and right, how shut in, how wide */ walls: [f32; 4], /** trees: how many, on which side, where one stands */ trees: (f32, f32, [f32; 2]), pub leafy: Vec<u16>,
    ground: [f32; 5], push: f32, coast: f32, brake: f32, squeal: f32, rack: f32, wet: f32, was_air: f32, was_low: f32, tread_me: i64, side: bool, was_on: i8, turn: usize, quarter: Option<i64>, far: Option<(f32, f32)>, birds_up: f32,
    pub radio: Radio, show: Programme, pub heat: f32, chase: f32, here: [f32; 3], fwd: [f32; 2],
}
const CHURCHES: [[f32; 2]; 11] = [[41.38382, 2.17635], [41.38185, 2.17404], [41.38382, 2.18201], [41.37930, 2.17940], [41.38230, 2.17190], [41.39490, 2.16870], [41.40020, 2.15765], [41.37970, 2.18880], [41.37610, 2.16930], [41.39930, 2.20350], [41.40345, 2.17433]];
const FOUNTAINS: [[f32; 2]; 6] = [[41.37117, 2.15175], [41.39008, 2.18653], [41.38745, 2.16950], [41.38765, 2.17035], [41.38007, 2.17511], [41.38967, 2.16773]];
/// The old town, where the ground is laid with setts.
const OLD: [&str; 4] = ["Gòtic", "Born", "Ribera", "Raval"];
fn key(r: &Run) -> u64 { (r.r as u64) << 32 ^ (r.t as i64 as u64) ^ 0xB05 << 48 }

impl Ears {
    pub fn new(dir: &str, leafy: Vec<u16>) -> Ears { Ears { radio: Radio::load(dir), leafy, walls: [40.0, 40.0, 0.0, 0.5], show: Programme { left: 6.0, what: 1, ..Default::default() }, ..Default::default() } }
    pub fn r(&mut self) -> f32 { self.n += 1; hash(self.n, 7331) }
    /// Whether something that comes now and then is due, `lo` to `hi` seconds after the last.
    pub fn due(&mut self, name: &'static str, lo: f32, hi: f32) -> bool { let r = self.r(); let t = self.t; let q = self.due.entry(name).or_insert(t + lo * 0.3 + r * (hi - lo) * 0.6); if t < *q { return false; } *q = t + lo + r * (hi - lo); true }
    /// Where the ears are, for a sound made between two rounds of listening.
    pub fn stand(&mut self, at: [f32; 3]) { self.here = at; }
    /// How something at a place reaches the ears. `near`: within this it is at its loudest; `far`: beyond this it is not heard.
    pub fn from(&self, x: f32, z: f32, near: f32, far: f32) -> (f32, Put) { let (dx, dz) = (x - self.here[0], z - self.here[2]); let d = dx.hypot(dz).max(0.01); let [fx, fz] = self.fwd; let (side, front) = ((dx * -fz + dz * fx) / d, (dx * fx + dz * fz) / d); let u = clamp((far - d) / (far * 0.35), 0.0, 1.0); (d, Put { gain: near / (near + (d - near * 0.5).max(0.0)) * u * u * (3.0 - 2.0 * u), rate: 1.0, low: clamp(15000.0 * (-d / 55.0).exp(), 900.0, 15000.0) * if front < 0.0 { 1.0 + front * 0.38 } else { 1.0 }, pan: side * 0.86 * clamp(d / 3.0, 0.0, 1.0), send: 0.22 + clamp(d / 120.0, 0.0, 0.35) }) }
}

impl Game {
    /// Something happens to the player or to the game. The old short names live on; each means a sound, or some notes in tune with the music.
    pub fn hear(&mut self, n: &str, v: f32) {
        if n == "step" { self.footfall(v * 1.6, 1.0); return; } let Some(s) = &mut self.sound else { return }; let near = Put::at(v); let j = 0.94 + 0.12 * self.ears.r();
        match n { "found" => s.sting(1, v), "ding" => s.sting(0, v * 1.2), "done" => s.sting(2, v), "click" => s.shot("tap", near.loud(v * 0.5).send(0.0), 0.0, Bus::Game), "hey" => { s.say(&Throat::of(false, 48, 77), "Ei! El bitllet!", near); } "snap" => s.shot("shutter", near.send(0.1), 0.0, Bus::Game), "thud" => s.shot("fall", near.rate(j), 0.0, Bus::Town), "flap" => s.shot(if self.mode == Mode::Fly { "beat" } else { "cloth" }, near.loud(v * 1.2).rate(j), 0.0, Bus::Town), "wings" => for k in 0..6 { s.shot("beat", near.loud(v * (1.0 - k as f32 * 0.12)).rate(j + 0.02 * k as f32).pan(0.3 - 0.1 * k as f32), k as f32 * 0.085, Bus::Town); }, "bell" => { s.shot("bell", near.loud(v * 1.1).send(0.35).rate(j), 0.0, Bus::Town); s.shot("bell", near.loud(v * 0.8).send(0.35).rate(j * 1.01), 0.17, Bus::Town); } "crash" => { s.shot("crash", near.send(0.3).rate(j), 0.0, Bus::Town); s.shot("fall", near.loud(v * 0.7), 0.02, Bus::Town); } n if s.has(n) => s.shot(n, near.send(0.25).rate(j), 0.0, Bus::Town), _ => {} }
    }
    /// The player says something without words on the screen.
    pub fn cry(&mut self, text: &str) { let (she, seed) = self.my_throat(); if let Some(s) = &mut self.sound { s.say(&Throat::of(she, 30, seed), text, Put::at(1.05)); } }
    fn my_throat(&self) -> (bool, i32) { let n = &self.cast[self.me.who]; (n.contains("woman") || n.contains("_f") || n.starts_with("mum"), 4242) }
    /// Somebody near by speaks: their own voice, from where they stand, in the tune of what they say.
    pub fn utter(&mut self, id: u32, text: &str) {
        if self.sound.is_none() || self.film.is_some() { return; } let e = self.cam.pos; let mut at = self.folk.all.iter().find(|p| p.id == id).map(|p| (p.x, p.z, p.she, p.age)); if self.deep.is_some() || at.is_none() { if let Some((a, _)) = self.act.heard.iter().find(|h| h.0.key == id) { at = Some((a.at.x, a.at.z, a.she, 25 + (hash(id as i32, 5) * 45.0) as u8)); } } let Some((x, z, she, age)) = at else { return };
        self.ears.here = [e.x, e.y, e.z]; let (d, p) = self.ears.from(x, z, 3.2, 26.0); let shut = d < 26.0 && self.deep.is_none() && { let (dx, dz) = (e.x - x, e.z - z); bike::room(&self.streets, x, z, dx / d, dz / d, d) < d - 1.0 }; if let Some(s) = &mut self.sound { s.say(&Throat::of(she, age, id as i32), text, Put { gain: p.gain * 1.30 * if shut { 0.35 } else { 1.0 }, low: if shut { 900.0 } else { p.low.max(3500.0) }, send: 0.3, ..p }); }
    }
    /// What the player walks on: the sound of the sole, how loud it is and how much weight is heard in it.
    fn sole(&self) -> (&'static str, f32, f32) {
        match self.me.on { Where::Street if self.white > 0.35 => ("turf", 0.50, 0.16), Where::Street => match self.streets.surface(self.me.x, self.me.z) { 2 => ("turf", 0.44, 0.22), 3 => ("grit", 0.23, 0.18), 4 => ("sand", 0.40, 0.24), 0 => ("step", 0.28, 0.36), _ => ("step", 0.35, 0.30) }, Where::Train(..) | Where::Bus(_) => ("plank", 0.27, 0.2), _ => ("step", 0.42, 0.28) }
    }
    /// One foot comes down. `hard`: 0.4 a stroll, 1 a run, more a landing.
    pub fn footfall(&mut self, hard: f32, rate: f32) {
        let (name, g, w) = self.sole(); let wet = if self.me.on == Where::Street && !self.streets.low.under() { self.wet() } else { 0.0 }; let e = &mut self.ears; e.side = !e.side; let (r1, r2) = (e.r(), e.r()); let pan = if e.side { 0.10 } else { -0.10 }; let Some(s) = &mut self.sound else { return };
        let p = Put::at(g * hard * (0.8 + 0.4 * r1)).rate(rate * (0.92 + 0.16 * r2) * if e.side { 1.02 } else { 0.98 }).pan(pan).send(0.22).low(5200.0 + 7000.0 * hard.min(1.2)); s.shot(name, p, 0.0, Bus::Town); s.shot("weight", Put::at(w * hard * hard.min(1.4) * 1.3).rate(0.9 + 0.2 * r1).pan(pan * 0.5), 0.0, Bus::Town);
        if wet > 0.25 && name != "turf" { s.shot("puddle", Put::at(0.30 * wet * hard.min(1.3) * if r2 < 0.25 { 1.7 } else { 0.7 }).rate(0.9 + 0.35 * r1).pan(pan), 0.004, Bus::Town); }
    }
    /// X at the wheel: the next station. Y: the radio on and off.
    pub fn tune(&mut self, step: usize) { let r = &mut self.ears.radio; if step == 0 { r.off = !r.off; } else { r.at = (r.at + step) % DIAL.len(); r.off = false; } r.on = None; r.hiss = if r.off { 0.0 } else { 0.55 }; if let (false, Some(s)) = (r.off, &mut self.sound) { let j = 0.9 + 0.3 * self.ears.r(); s.shot("tuning", Put::at(0.30).rate(j).send(0.0).low(6000.0), 0.0, Bus::Game); } let (a, b) = self.on_air(); self.say(a, b, 4.0); }
    /// The station and what it plays.
    pub fn on_air(&mut self) -> (String, String) { let r = &self.ears.radio; if r.off { return (t!("Radio off"), String::new()); } let s = &DIAL[r.at]; let q = r.playing(r.at, self.air_time()).and_then(|q| r.tracks.get(&q.0)); (format!("{}  ·  {}", s.name, s.fm), q.map_or(String::new(), |q| if q.artist.is_empty() { q.title.clone() } else { format!("{}  ·  {}", q.title, q.artist) })) }
    fn air_time(&self) -> f64 { self.clock.t.rem_euclid(86400.0 * 7.0) }

    /// Sets the desk to what goes on round the player.
    pub fn listen(&mut self, dt: f32) {
        let Some(mut s) = self.sound.take() else { return }; let mut q = std::mem::take(&mut self.ears); q.t += dt; let e = self.cam.pos; let f = self.cam.rot() * Vec3::NEG_Z; let l = f.x.hypot(f.z).max(1e-3); q.here = [e.x, e.y, e.z]; if l > 0.02 { q.fwd = [f.x / l, f.z / l]; }
        let deep = self.deep.is_some(); let inside = deep || matches!(self.me.on, Where::Room) && self.mode == Mode::Foot; let film = self.film.is_some(); let up = if self.mode == Mode::Fly { clamp((self.bird.over - 12.0) / 60.0, 0.0, 1.0) } else { 0.0 }; let out = if inside { 0.0 } else { 1.0 - up * 0.85 };
        q.scan -= dt; if q.scan <= 0.0 { q.scan = 0.25; self.survey(&mut q); }
        self.room_tone(&mut q, &mut s, deep, inside, up); self.motors(&mut q, &mut s, dt, out); self.rails(&mut q, &mut s, deep); self.own_wheels(&mut q, &mut s, dt); self.footsteps(&mut q, &mut s, out); self.weather_and_town(&mut q, &mut s, out, up, inside); if out > 0.5 && !film { self.now_and_then(&mut q, &mut s); } self.bells(&mut q, &mut s, out.max(0.25)); self.band(&mut q, &mut s, dt, out);
        s.tick(dt); self.ears = q; self.sound = Some(s);
    }
    /// Four times a second: the walls and the trees round the ears.
    fn survey(&self, q: &mut Ears) {
        let [x, _, z] = q.here; let yaw = q.fwd[0].atan2(-q.fwd[1]); let (mut shut, mut wide) = (0.0, 0.0); if self.streets.low.under() { q.walls = [6.0, 6.0, 1.0, 0.0]; } else {
            for i in 0..8 { let a = yaw + i as f32 * std::f32::consts::FRAC_PI_4; let d = (1..12).map(|k| k as f32 * 4.0 - 1.0).find(|d| self.streets.indoors(x + a.sin() * d, z - a.cos() * d)); let k = d.map_or(0.0, |d| clamp(17.0 / (d + 5.0) * 0.75, 0.0, 1.0)); if i == 2 { q.walls[1] = d.unwrap_or(46.0); } if i == 6 { q.walls[0] = d.unwrap_or(46.0); } shut += k / 8.0; if d.is_some_and(|d| d > 18.0) { wide += 0.125; } } q.walls[2] = clamp(shut * 1.3 - 0.1, 0.0, 1.0); q.walls[3] = wide; }
        let (mut n, mut side, mut one) = (0.0, 0.0, q.trees.2); let mut tree = |tx: f32, tz: f32| { let (dx, dz) = (tx - x, tz - z); let d = dx.hypot(dz); if d < 34.0 { let k = 1.0 - d / 34.0; n += k; side += (dx * -q.fwd[1] + dz * q.fwd[0]) * k; if d < 26.0 { one = [tx, tz]; } } };
        for c in self.cells.values() { for p in &c.puts { if (p.inst.pos[0] - x).abs() < 34.0 && (p.inst.pos[2] - z).abs() < 34.0 && q.leafy.contains(&p.model) { tree(p.inst.pos[0], p.inst.pos[2]); } } } self.woods.near(x, z, 26.0, |t| tree(t.x, t.z)); q.trees = (n, if n > 0.0 { clamp(side / n / 14.0, -0.6, 0.6) } else { 0.0 }, one);
    }
    fn room_tone(&self, q: &mut Ears, s: &mut crate::sound::Sound, deep: bool, inside: bool, up: f32) {
        let none = [[0.05, 0.0]; 2]; s.space(match self.me.on {
            Where::Room if self.mode == Mode::Foot => { let r = self.visit.room.as_ref().map_or(0.3, |r| r.echo); Space { t60: 0.35 + r * r * 4.4, wet: 0.25 + r * 0.75, damp: 2600.0 + 2600.0 * (1.0 - r), slap: none } }
            Where::Train(..) | Where::Bus(_) if self.mode == Mode::Foot => Space { t60: 0.32, wet: 0.45, damp: 3000.0, slap: none },
            _ if deep => Space { t60: 2.1, wet: 0.85, damp: 3800.0, slap: [[0.062, 0.25], [0.047, 0.25]] },
            _ if self.streets.low.under() => Space { t60: 2.6, wet: 1.0, damp: 3200.0, slap: [[0.036, 0.5], [0.041, 0.5]] },
            _ => { let [l, r, shut, wide] = q.walls; let k = 1.0 - up; let w = |d: f32| if d < 45.0 { clamp(17.0 / (d + 5.0) * 0.75, 0.0, 1.0) * 0.45 * k } else { 0.0 }; Space { t60: 0.6 + shut * 0.5 + wide * 1.0, wet: (0.10 + shut * 0.45 + wide * 0.25) * k, damp: 4200.0, slap: [[2.0 * l / 343.0, w(l)], [2.0 * r / 343.0, w(r)]] } } }); s.muffle(if inside && !deep { 20000.0 } else { 20000.0 - 12000.0 * up });
    }

    // ---------- wheels
    /// Turns the speed of a wheel into an engine: gears, load, idling, the pitch of coming and going; and asks for its loops.
    fn engine(q: &mut Motor, s: &crate::sound::Sound, k: u64, en: &Engine, v: f32, p: Put, d: f32, dt: f32, t: f32, wet: f32) {
        if q.gear == 0 { q.gear = 1; q.rev = 1.0; q.pv = v; } q.seen = true; q.acc = damp(q.acc, clamp((v - q.pv) / dt, -6.0, 4.0), 5.0, dt); q.pv = v; let was = q.far.replace(d).unwrap_or(d); let c = clamp((d - was) / dt, -45.0, 45.0); q.close = damp(q.close, if c.abs() > 44.0 { 0.0 } else { c }, 9.0, dt); let bend = 1.0 / (1.0 + q.close / 343.0 * 1.25); q.shut = damp(q.shut, q.want, 5.0, dt); let sh = q.shut; let load = clamp(q.acc / 1.5, 0.0, 1.0);
        let p = Put { gain: p.gain * (1.0 - 0.62 * sh), low: (p.low * (1.0 - 0.84 * sh)).max(260.0), send: p.send + 0.35 * sh, ..p }; let mut low = p.low; let (mut a, mut b) = (0.0, 0.0); let rate;
        if en.ev { rate = clamp(0.35 + v * 0.17, 0.35, en.hi); a = en.g * clamp(v / 3.0, 0.0, 1.0) * (0.55 + load * 0.7); } else {
            const TOP: [f32; 5] = [0.0, 4.6, 8.2, 12.5, 30.0]; if v > TOP[q.gear] && q.gear < 4 { q.gear += 1; q.dip = 0.25; } else if q.gear > 1 && v < TOP[q.gear - 1] * 0.74 { q.gear -= 1; } q.dip = (q.dip - dt).max(0.0);
            let to = if en.belt > 0.0 { 1.0 + clamp(v / en.belt, 0.0, 1.0) * (en.hi - 1.0) } else { (v / if q.gear == 4 { 15.0 } else { TOP[q.gear] } * en.hi * 0.78 + load * 0.25).max(1.0) }; q.rev = damp(q.rev, to, 6.0, dt); let mut g = 1.75 * en.g * (0.34 + ((q.rev - 1.0) * 1.4).min(1.0) * 0.3 + (q.rev - 1.0) * 0.12 + load * 0.34) * if q.dip > 0.0 { 0.55 } else { 1.0 }; q.still = if v < 0.15 { q.still + dt } else { 0.0 }; if en.cut && q.still > 2.5 { g *= 0.12; }
            low = low.min(1900.0 + q.rev * 1300.0 + load * 2200.0); let hunt = 1.0 + clamp(1.6 - q.rev, 0.0, 0.6) * 0.03 * ((t * 1.1 + k as f32 % 7.0).sin() + 0.6 * (t * 2.9 + k as f32 % 5.0).sin()); rate = q.rev * hunt; let u = if en.run.is_some() { clamp((q.rev - 1.1) / 0.75, 0.0, 1.0) * std::f32::consts::FRAC_PI_2 } else { 0.0 }; a += g * u.cos(); b = g * u.sin();
        }
        s.bed(k, en.name, Put { gain: a * p.gain, rate: rate * bend, low, ..p }, 0.1); if let Some(n) = en.run { s.bed(k, n, Put { gain: b * p.gain, rate: rate / RUN * bend, low, ..p }, 0.1); } s.bed(k, "asphalt", Put { gain: p.gain * en.roll * clamp(v / 9.0, 0.0, 1.3).powf(1.4) * (1.0 + wet * 0.4) * 1.25, rate: clamp(0.6 + v * 0.03, 0.5, 1.1) * bend, ..p }, 0.1);
    }
    /// The dozen loudest things on the road are heard one by one; the rest are part of the hum of the town.
    fn motors(&self, q: &mut Ears, s: &mut crate::sound::Sound, dt: f32, out: f32) {
        let low = self.streets.low.under(); let mut l: Vec<(f32, u64, &'static Engine, f32, f32, f32, f32)> = Vec::new(); if out > 0.0 && self.film.is_none() || low { for c in &self.life.cars { if c.deep() != low { continue; } let (dx, dz) = (c.x - q.here[0], c.z - q.here[2]); let d = dx.hypot(dz); if d < 105.0 { let en = engine(c.kind, c.id); l.push(((en.g + en.roll * 0.5) * 4.5 / (4.5 + d) * (0.6 + c.v * 0.06), c.id as u64, en, c.v, c.x, c.z, d)); } } if !low { for b in &self.buses { let d = (b.2.x - q.here[0]).hypot(b.2.z - q.here[2]); if d < 105.0 { l.push((5.0 / (4.5 + d), key(&b.0), &COACH, b.1.v, b.2.x, b.2.z, d)); } } } }
        l.sort_by(|a, b| b.0.total_cmp(&a.0)); l.truncate(12); q.turn = q.turn.wrapping_add(1); for m in q.motors.values_mut() { m.seen = false; } let own = if self.mode == Mode::Foot && matches!(self.me.on, Where::Bus(_)) { 0.5 } else { 1.0 };
        for (i, (_, k, en, v, x, z, d)) in l.iter().enumerate() { let (_, p) = q.from(*x, *z, 4.5, 105.0); let mut m = q.motors.remove(k).unwrap_or_default(); if q.turn % 12 == i && *d < 80.0 && !low { let (dx, dz) = ((q.here[0] - x) / d, (q.here[2] - z) / d); m.want = if bike::room(&self.streets, *x, *z, dx, dz, *d) < d - 1.5 { 1.0 } else { 0.0 }; } if en.air && m.pv > 0.35 && *v <= 0.35 && *d < 45.0 { let r = 0.92 + 0.16 * q.r(); s.shot("airbrake", Put { gain: p.gain * 0.5, rate: r, ..p }, 0.0, Bus::Town); }
            Game::engine(&mut m, s, *k, en, *v, Put { gain: p.gain * out.max(if low { 1.0 } else { 0.0 }) * own, ..p }, *d, dt, q.t, self.wet()); q.motors.insert(*k, m); }
        // what the player drives
        if matches!(self.mode, Mode::Drive | Mode::Sail) && self.film.is_none() { let v = self.car.v.abs(); let mut m = q.motors.remove(&1).unwrap_or_default(); if self.mode == Mode::Sail { m.seen = true; m.rev = damp(m.rev.max(0.8), 0.9 + v * 0.13, 3.0, dt); s.bed(1, "bus", Put::at(0.42).rate(m.rev).low(1700.0 + v * 160.0), 0.12); s.bed(1, "river", Put::at(0.05 + clamp(v / 12.0, 0.0, 1.0) * 0.5).rate(0.9 + v * 0.02).low(5000.0), 0.3); } else { let en = engine(self.car.kind, self.car.tint); Game::engine(&mut m, s, 1, en, v, Put::at(0.62).low(7000.0).send(0.16), 0.0, dt, q.t, self.wet()); s.bed(1, "scrub", Put::at(clamp(self.car.slide.abs() / 5.0 - 0.12, 0.0, 1.0) * 0.6).rate(0.8 + v * 0.02).low(5000.0), 0.05); s.bed(1, "wind", Put::at(clamp(v / 32.0, 0.0, 1.0).powf(1.6) * 0.4).rate(0.8).low(500.0 + v * 60.0), 0.2); } q.motors.insert(1, m); }
        q.motors.retain(|_, m| m.seen);
    }
    /// Metro, trains and trams: the iron underneath, the motors that sing as they pull away, and the doors.
    fn rails(&mut self, q: &mut Ears, s: &mut crate::sound::Sound, deep: bool) {
        let mut open = 0.0f32; let mut l: Vec<(f32, Run, f32, f32, f32, bool)> = Vec::new(); if deep || self.trams || self.open_track.is_some() { let train = deep || self.open_track.is_some(); for r in &self.tr.live { let k = self.tr.line(*r).kind; if k == BUS || !train && k != TRAM { continue; } let Some(n) = self.tr.state(*r, self.clock.t) else { continue }; let o = self.tr.place(*r, n.m, 40.0); let on = matches!(self.me.on, Where::Train(w, ..) if w == *r); let d = if on { 0.0 } else { Vec3::new(o.x, o.y, o.z).distance(self.cam.pos) }; if d > 160.0 { continue; } if d < 60.0 { open = open.max(n.open); } l.push((d, *r, n.v, o.x, o.z, on)); } }
        l.sort_by(|a, b| a.0.total_cmp(&b.0)); for (d, r, v, x, z, on) in l.into_iter().take(3) { let (_, mut p) = q.from(x, z, 22.0, 160.0); if on { p = Put::at(0.9).send(0.12).low(2600.0); } let k = key(&r); let fast = clamp(v / 14.0, 0.0, 1.2); s.bed(k, "train", Put { gain: p.gain * fast.powf(0.8) * 0.62, rate: 0.55 + fast * 0.5, low: p.low.min(if deep { 5200.0 } else { 7000.0 }), ..p }, 0.15); s.bed(k, "motorwhine", Put { gain: p.gain * clamp(v / 2.0, 0.0, 1.0) * (1.25 - fast).max(0.15) * 0.34, rate: 0.3 + v * 0.105, low: p.low.min(4200.0), ..p }, 0.12); if d < 1.0 { s.bed(k, "hum", Put::at(0.18).rate(1.3).low(700.0), 0.4); } }
        if open >= 0.05 && self.open_was < 0.05 { s.shot("chime", Put::at(0.26).send(0.5), 0.0, Bus::Town); } if open < 0.95 && self.open_was >= 0.95 { s.shot("doors", Put::at(0.36).send(0.4), 0.0, Bus::Town); } self.open_was = open;
    }
    /// The bike: tyres on whatever is underneath, chain, hub, motor, brakes, the rack that rattles, and the wind.
    fn own_wheels(&self, q: &mut Ears, s: &mut crate::sound::Sound, dt: f32) {
        let fly = self.mode == Mode::Fly && !self.bird.sits; if fly { let Bird { v, dive, .. } = self.bird; s.bed(2, "wind", Put::at(0.10 + clamp(v / 24.0, 0.0, 1.2).powi(2) * 0.55 + if dive { 0.2 } else { 0.0 }).rate(0.75 + v * 0.02).low(700.0 + v * 210.0).send(0.0), 0.15); }
        if self.mode != Mode::Ride || self.follow().is_some() || self.film.is_some() || self.talk.is_some() { q.was_air = 0.0; return; } let b = &self.bike; let v = b.v.abs(); let air = b.air > 0.0; let k = |c| self.keys.contains(&c); let brake = (k(KeyCode::KeyS) || k(KeyCode::ArrowDown)) && b.v > 0.3; let old = OLD.iter().any(|n| self.place.1.contains(n));
        let on = self.streets.surface(b.x, b.z); let g = match on { 1 if old => 1, 0 if old && !self.streets.net.nearest(b.x, b.z, 12.0, 9).is_some_and(|n| self.streets.net.rank[n.e as usize] >= 3) => 1, 1 => 2, 2 => 4, 3 | 4 => 3, _ => 0 }; for (i, m) in q.ground.iter_mut().enumerate() { *m = damp(*m, (i == g) as i32 as f32, 14.0, dt); } let [asphalt, setts, paving, gravel, grass] = q.ground; let roll = if air { 0.0 } else { clamp(v / 10.0, 0.0, 1.4).powf(0.75) }; let echo = 0.05 + q.walls[2] * 0.13; let own = |gain: f32| Put::at(gain).send(echo);
        s.bed(2, "asphalt", own(roll * 0.42 * (asphalt + paving * 0.25)).rate(0.72 + v * 0.036).low(700.0 + v * 330.0), 0.06); s.bed(2, "gravel", own(roll * 0.62 * gravel).rate(0.7 + v * 0.05).low(9000.0), 0.06); s.bed(2, "grass", own(roll * 0.45 * grass).rate(0.7 + v * 0.05).low(5000.0), 0.06);
        // laid stones come in three speeds, so that a stone does not turn into a pebble
        let mut paced = |names: [&str; 3], at: [f32; 3], gain: f32, low: f32| { let k = if v > at[1] { 1 } else { 0 }; let u = clamp((v.max(0.4) / at[k]).ln() / (at[k + 1] / at[k]).ln(), 0.0, 1.0) * std::f32::consts::FRAC_PI_2; for i in 0..3 { let w = if i == k { u.cos() } else if i == k + 1 { u.sin() } else { 0.0 }; s.bed(2, names[i], own(gain * w).rate(clamp(v / at[i], 0.12, 1.9)).low(low), 0.05); } };
        paced(["setts3", "setts7", "setts13"], [3.0, 7.0, 13.0], roll * 0.7 * setts, 1500.0 + v * 260.0); paced(["paving3", "paving7", "paving13"], [3.0, 7.0, 13.0], roll * 0.5 * paving, 1300.0 + v * 260.0); q.coast = damp(q.coast, (b.effort < 0.4 && v > 0.6 && b.skid < 0.5) as i32 as f32, 16.0, dt); paced(["hub3", "hub6", "hub11"], [3.0, 6.0, 11.0], q.coast * 0.19 * clamp(v / 3.0, 0.35, 1.0), 7000.0);
        q.wet = damp(q.wet, self.wet(), 2.0, dt); s.bed(2, "spray", own(if air { 0.0 } else { clamp(v / 11.0, 0.0, 1.3).powf(1.3) * 0.24 * q.wet * (1.0 - grass) }).rate(0.8 + v * 0.025).low(9000.0), 0.1); let push = b.effort * if v < 0.3 { 0.4 } else { 1.0 }; q.push = damp(q.push, push, 8.0, dt); s.bed(2, "chain", own(q.push * (0.14 + 0.1 * b.stand)).rate(clamp(b.cadence / 6.283, 0.35, 2.0)).low(3600.0), 0.05); s.bed(2, "assist", own(if v < 8.5 { q.push * clamp(v / 1.2, 0.0, 1.0) * 0.09 } else { 0.0 }).rate(clamp(0.35 + v * 0.135, 0.35, 1.5)).low(1500.0 + v * 260.0), 0.2);
        let rough = [0.2, 0.75, 0.35, 0.8, 0.6][g]; q.rack = damp(q.rack, if air { 0.0 } else { clamp(rough * v * 0.16, 0.0, 1.0).powf(1.3) + b.jolt.abs().min(1.0) * 0.8 }, 12.0, dt); s.bed(2, "rack", own(q.rack * 0.28).rate(0.95 + v * 0.008).low(6000.0), 0.05); q.brake = damp(q.brake, brake as i32 as f32, 10.0, dt); s.bed(2, "rub", own(q.brake * clamp(v / 5.0, 0.0, 1.0) * 0.22).rate(0.6 + v * 0.07).low(2600.0), 0.05); q.squeal = damp(q.squeal, if brake && self.wet() > 0.25 && v < 9.0 { clamp(v / 1.6, 0.0, 1.0) * clamp((9.0 - v) / 4.0, 0.0, 1.0) } else { 0.0 }, 5.0, dt); s.bed(2, "squeal", own(q.squeal * 0.18 * self.wet()).rate(0.93 + v * 0.012).low(5200.0), 0.08); s.bed(2, "scrub", own(b.skid * clamp(v / 4.0, 0.0, 1.0) * 0.5).rate(0.8 + v * 0.03).low(4200.0), 0.04);
        let gust = 1.0 + 0.22 * (q.t * 0.7).sin() * (q.t * 0.31 + 1.0).sin(); s.bed(2, "wind", Put::at(clamp((v - 1.2) / 13.0, 0.0, 1.15).powf(1.6) * 0.5 * gust).rate(0.78 + v * 0.025).low(500.0 + v * 260.0).pan(clamp(self.look * 0.25, -0.4, 0.4)).send(0.0), 0.12);
        if q.was_air > 0.18 && !air { let h = clamp(q.was_air * 0.8, 0.2, 0.7); s.shot("knock", own(h), 0.0, Bus::Town); s.shot("gear", own(h * 0.35).rate(0.8), 0.01, Bus::Town); s.shot("weight", own(h * 0.8), 0.0, Bus::Town); } q.was_air = if air { b.air } else { 0.0 }; if (q.was_on == 0) != (on == 0) && q.was_on >= 0 && on >= 0 && v > 1.0 && !air { let r = 0.9 + 0.25 * q.r(); s.shot("knock", own(clamp(0.10 + v * 0.026, 0.1, 0.36)).rate(r), 0.0, Bus::Town); s.shot("knock", own(clamp(0.08 + v * 0.02, 0.1, 0.28)).rate(r * 1.05), clamp(1.11 / v, 0.03, 0.6), Bus::Town); } q.was_on = on; if self.wet() > 0.5 && v > 3.0 && q.due("splash", 1.5, 6.0) { let r = 0.9 + 0.3 * q.r(); s.shot("splash", own(0.22).rate(r), 0.0, Bus::Town); }
    }
    /// Other people's footsteps, close by.
    fn footsteps(&self, q: &mut Ears, s: &mut crate::sound::Sound, out: f32) {
        if self.film.is_some() { return; }
        if out > 0.3 { for p in self.folk.all.iter().filter(|p| p.event == on::SKATERS && p.mood == crate::folk::Mood::Stage && !p.held) { let up = (p.lift > 0.12) as u8; if q.tread.insert(p.id | 1 << 30, up).is_some_and(|w| w != up) { let (d, g) = q.from(p.x, p.z, 4.0, 45.0); if d < 45.0 { let r = 0.9 + 0.2 * q.r(); s.shot("plank", Put { gain: g.gain * if up == 1 { 0.7 } else { 1.0 }, rate: r * if up == 1 { 1.5 } else { 1.15 }, send: 0.4, ..g }, 0.0, Bus::Town); } } } }
        let mut n = 0; let mut step = |q: &mut Ears, id: u32, x: f32, z: f32, phase: f32, v: f32, name: &str| { let foot = (phase.rem_euclid(1.0) * 2.0) as u8; let was = q.tread.insert(id, foot); if was.is_none() || was == Some(foot) || v < 0.3 || n > 3 { return; } n += 1; let (_, p) = q.from(x, z, 2.0, 14.0); let r = 0.88 + 0.12 * hash(id as i32, 5) + 0.12 * q.r(); s.shot(name, Put { gain: p.gain * if name == "grit" { 0.13 } else { 0.24 } * (0.7 + v * 0.2).min(1.5), rate: r, send: 0.3, ..p }, 0.0, Bus::Town); };
        if out > 0.3 && !self.streets.low.under() { for p in &self.folk.all { let (dx, dz) = (p.x - q.here[0], p.z - q.here[2]); if p.on != On::Street || p.held || dx * dx + dz * dz > 170.0 { continue; } let name = match self.streets.surface(p.x, p.z) { 2 => "turf", 3 => "grit", 4 => "sand", _ => ["step0", "step1", "step2", "step3", "step4", "step5"][(p.id * 7 % 6) as usize] }; step(q, p.id, p.x, p.z, p.phase, p.v, name); } }
        for (a, d) in &self.act.heard { if *d < 13.0 { step(q, a.key, a.at.x, a.at.z, a.phase, a.v, "step"); } } if q.tread.len() > 400 { q.tread.clear(); }
        // the player's own feet come down with the picture of them
        if self.mode == Mode::Foot && self.act.fallen.is_none() && self.me.h <= 0.01 && self.me.v.abs() > 0.25 && self.act.own.sits.is_none() && self.follow().is_none() { let foot = (self.me.phase * 2.0).floor() as i64; if foot != q.tread_me { q.tread_me = foot; q.was_low = 1.0; } }
    }
    /// The rain, the leaves, the sea, the people, and the hum that is always there.
    fn weather_and_town(&self, q: &mut Ears, s: &mut crate::sound::Sound, out: f32, up: f32, inside: bool) {
        let w = self.week; let e = self.cam.pos; let wet = self.wet(); let t = q.t; let low = self.streets.low.under(); let open = if low { 0.0 } else { 1.0 }; let trees = clamp(q.trees.0 / 5.0, 0.0, 1.0); let side = q.trees.1; let squall = 1.0 + 0.2 * (t * 0.19).sin() * (t * 0.083 + 1.0).sin() + 0.09 * (t * 0.47 + 2.0).sin();
        s.bed(3, "hum", Put::at((out.max(up * 0.9) * (0.10 + 0.13 * w.cars) + if self.deep.is_some() && !self.visit.room.as_ref().is_some_and(|r| r.holy) { 0.11 } else if inside { 0.04 } else { 0.0 }) * (1.0 + 0.12 * (t * 0.13).sin())).low(if up > 0.3 { 900.0 } else { 1500.0 - 600.0 * low as i32 as f32 }).send(0.0), 0.6);
        // in a house, the rain is on the other side of the wall; in a station it is not heard at all
        let house = self.me.on == Where::Room && self.mode == Mode::Foot; let rain = if house { 0.35 } else if self.deep.is_some() { 0.0 } else { 1.0 - up * 0.6 }; s.bed(3, "rain", Put::at(wet * 0.27 * squall * rain * (1.0 - 0.6 * low as i32 as f32) * (1.0 - trees * 0.3)).low(if house { 520.0 } else if low { 2200.0 } else { 11000.0 }).send(0.0), 0.3); let near = wet * out * open; s.bed(3, "patter", Put::at(near * 0.36 * squall.powf(1.6) * (1.0 - trees * 0.2)).low(12000.0).send(0.0), 0.3); s.bed(3, "leafrain", Put::at(near * trees * 0.28 * squall).low(8000.0).pan(side).send(0.0), 0.3); if self.mode == Mode::Drive { s.bed(3, "brolly", Put::at(wet * 0.22 * open).low(3200.0).send(0.0), 0.3); }
        let gust = 0.6 + 0.4 * (t * 0.23).sin() * (t * 0.11 + 2.0).sin(); s.bed(3, "leaves", Put::at(out * open * trees * 0.19 * gust * (1.0 - wet * 0.4)).low(5500.0).pan(side).send(0.0), 0.5);
        let shore = ((1750.0 - e.x).max(0.0).min((700.0 - e.z).max(0.0) + 300.0) / 350.0).min(1.0); let coast = out.max(up * 0.3) * (1.0 - shore) * if self.streets.surface(e.x, e.z) == 4 || self.mode == Mode::Sail || e.x > 1650.0 { 1.0 } else { 0.0 }; s.bed(3, "waves", Put::at(coast * 0.42).low(1100.0 + 7000.0 * coast).pan(0.2 * (t * 0.05).sin()).send(0.0), 0.5);
        for (i, f) in FOUNTAINS.iter().enumerate() { let [x, z] = crate::folk::project(f[0], f[1]); let (d, p) = q.from(x, z, 10.0, 120.0); if d < 120.0 && out > 0.0 { s.bed(40 + i as u64, "fountain", Put { gain: p.gain * 0.55 * out, ..p }, 0.3); } }
        // people: how thick the crowd is, and where its middle lies
        let (mut c, mut cx, mut cz) = (0.0f32, 0.0, 0.0); let mut add = |x: f32, z: f32, k: f32| { let (dx, dz) = (x - e.x, z - e.z); let d2 = dx * dx + dz * dz; if d2 < 1600.0 { let k = k / (1.0 + d2 / 90.0); c += k; cx += dx * k; cz += dz * k; } }; if self.deep.is_none() { for p in &self.folk.all { if p.on == On::Street { add(p.x, p.z, if p.v > 0.1 { 0.5 } else { 1.0 }); } } } else { for (a, _) in &self.act.heard { add(a.at.x, a.at.z, 2.2); } }
        let pan = if c > 0.0 { clamp((cx * -q.fwd[1] + cz * q.fwd[0]) / c / 9.0, -0.5, 0.5) } else { 0.0 }; let quiet = if self.visit.room.as_ref().is_some_and(|r| r.holy) && house { 0.25 } else { 1.0 }; let roar = self.fun.roar; let cheer = self.folk.events.iter().filter(|v| v.n > 25).map(|v| out / (1.0 + ((v.at[0] - e.x).hypot(v.at[1] - e.z) / 18.0).powi(2))).fold(0.0f32, f32::max); s.bed(3, "crowd", Put::at((clamp((c - 0.6) / 9.0, 0.0, 1.3).powf(1.1) * 0.24 * if wet > 0.5 && !inside { 0.6 } else { 1.0 } + cheer * 0.22 + roar * 0.42) * quiet * out.max(if inside { 1.0 } else { 0.0 })).rate(1.0 + roar * 0.10).low(1900.0 + c * 320.0 + roar * 5000.0).pan(pan).send(0.25), 0.4);
        // the nearest table outside a bar
        if out > 0.3 && w.tables > 0 { if let Some(c) = self.fun.chairs.iter().min_by(|a, b| (a[0] - e.x).hypot(a[2] - e.z).total_cmp(&(b[0] - e.x).hypot(b[2] - e.z))) { let (d, p) = q.from(c[0], c[2], 5.0, 36.0); if d < 36.0 { let full = clamp(w.tables as f32 / 13.0, 0.0, 1.0); s.bed(4, "terrace", Put { gain: p.gain * full * 0.62, low: p.low.min(3800.0), ..p }, 0.4); if d < 26.0 { let j = (q.r() - 0.5) * 4.0; let r = 0.9 + 0.22 * q.r(); if q.due("cutlery", 0.7, 2.6) { s.shot("cutlery", Put { gain: p.gain * 0.16 * full.max(0.3), rate: r, ..p }, 0.0, Bus::Town); } if w.h > 11.5 && q.due("clink", 3.0, 9.0) { s.shot("clink", Put { gain: p.gain * 0.13, rate: r, pan: clamp(p.pan + j * 0.05, -0.9, 0.9), ..p }, 0.0, Bus::Town); } if w.h > 12.0 && q.due("laugh", 10.0, 28.0) { s.shot("laugh", Put { gain: p.gain * 0.2, rate: 0.82 + 0.5 * q.r(), ..p }, 0.0, Bus::Town); } } } } }
    }
    /// The single sounds of a town: birds, horns, shutters, drops from the balconies, a siren far off.
    fn now_and_then(&self, q: &mut Ears, s: &mut crate::sound::Sound) {
        let h = self.week.h; let day = (7.0..self.clock.sunset() + 0.3).contains(&h); let wet = self.wet(); let low = self.streets.low.under(); let [x, _, z] = q.here; if low { return; } let j = |q: &mut Ears, w: f32| (q.r() - 0.5) * w;
        self.bird_calls(q, s); let _ = (day, wet);
        let near = |up: bool| self.pigeons.all.iter().filter(|b| b.up == up).map(|b| (b.p.x, b.p.z, (b.p.x - x).hypot(b.p.z - z))).min_by(|a, b| a.2.total_cmp(&b.2)); if let Some((a, b, d)) = near(false) { let many = self.pigeons.all.iter().filter(|b| !b.up && (b.p.x - x).hypot(b.p.z - z) < 14.0).count() as f32; let k = (9.0 / many.max(9.0)).max(0.07); if d < 17.0 && q.due("coo", 2.5 * k, 8.0 * k) { let (_, p) = q.from(a, b, 3.0, 26.0); let r = 0.94 + 0.14 * q.r(); s.shot("coo", Put { gain: p.gain * 0.34, rate: r, ..p }, 0.0, Bus::Town); } } if let Some((a, b, d)) = near(true) { if d < 40.0 { let (_, p) = q.from(a, b, 5.0, 40.0); s.bed(5, "wings", Put { gain: p.gain * 0.6, ..p }, 0.12); } }
        // what alive.rs has put there is heard too
        let (_, month, _) = crate::clock::date(self.clock.today()); let warm = matches!(month, 6..=9); let sunset = self.clock.sunset(); if let Some([a, up, b]) = self.alive.swift(self.time as f32) { if q.due("swift", 0.7, if h > sunset - 2.2 || h < 9.0 { 3.2 } else { 11.0 }) { let (_, p) = q.from(a, b, 26.0, 150.0); let r = 0.9 + 0.2 * q.r(); s.shot("swift", Put { gain: p.gain * 0.16 * (30.0 / up.max(12.0)).min(1.4), rate: r, low: p.low.max(6000.0), send: 0.5, ..p }, 0.0, Bus::Town); } }
        // the starlings chatter all at once over where they sleep
        if let Some((c, k)) = self.murmur() { if q.due("murmur", 0.10, 0.34) { let (a, b) = (c.x + j(q, 60.0), c.z + j(q, 60.0)); let (_, p) = q.from(a, b, 45.0, 330.0); let r = 0.85 + 0.3 * q.r(); s.shot("starling", Put { gain: p.gain * 0.10 * k, rate: r, send: 0.7, ..p }, 0.0, Bus::Town); } }
        if q.due("bark", 9.0, 40.0) { let l: Vec<_> = self.alive.dogs().map(|d| (d.0, d.1, (d.1.x - x).hypot(d.1.z - z))).filter(|d| d.2 < 60.0).collect(); if !l.is_empty() { let d = &l[(q.r() * l.len() as f32) as usize % l.len()]; let (_, p) = q.from(d.1.x, d.1.z, 7.0, 85.0); let r = 0.8 + 0.5 * hash(d.0 as i32, 77); let n = 1 + (q.r() * 2.9) as i32; for k in 0..n { let j = 0.97 + 0.06 * q.r(); s.shot("bark", Put { gain: p.gain * 0.30, rate: r * j, send: 0.5, ..p }, k as f32 * 0.34, Bus::Town); } } }
        if self.alive.dogs().any(|d| d.2 && (d.1.x - x).hypot(d.1.z - z) < 7.0) && q.due("tag", 0.35, 1.1) { let d = self.alive.dogs().filter(|d| d.2).map(|d| (d.1, (d.1.x - x).hypot(d.1.z - z))).min_by(|a, b| a.1.total_cmp(&b.1)); if let Some((d, _)) = d { let (_, p) = q.from(d.x, d.z, 2.0, 9.0); let r = 0.9 + 0.25 * q.r(); s.shot("tag", Put { gain: p.gain * 0.07, rate: r, ..p }, 0.0, Bus::Town); } }
        // cicadas by day and crickets by night, where there are trees, in the hot months
        if warm && wet < 0.2 { let green = clamp(q.trees.0 / 4.0, 0.0, 1.0); let side = q.trees.1; let sing = 0.75 + 0.25 * (q.t * 0.31).sin(); if matches!(month, 7 | 8) && (10.5..20.5).contains(&h) { s.bed(7, "cicada", Put::at(green * 0.075 * sing).low(9000.0).pan(side).send(0.1), 1.2); } if h > sunset + 0.6 || h < 5.0 { s.bed(7, "cricket", Put::at(green * 0.055 * sing).low(9000.0).pan(side).send(0.1), 1.2); } }
        // trades that still announce themselves: the man with the gas bottles, and the knife grinder with his pan pipe
        let morning = !self.week.free && (9.0..13.5).contains(&h) && wet < 0.4; let round = |q: &mut Ears, d: f32| { let g = q.r() * 6.28; (x + g.cos() * d, z + g.sin() * d) }; if morning && q.walls[2] > 0.2 && q.due("butane", 95.0, 260.0) { let (a, b) = round(q, 34.0); let (_, p) = q.from(a, b, 14.0, 120.0); for k in 0..5 { let r = 0.96 + 0.08 * q.r(); s.shot("butane", Put { gain: p.gain * 0.42, rate: r, send: 0.8, ..p }, k as f32 * 0.31 + if k > 2 { 0.35 } else { 0.0 }, Bus::Town); } s.say(&Throat::of(false, 44, 911), "Butanooo!", Put { gain: p.gain * 1.1, send: 0.8, ..p }); }
        if morning && q.due("grinder", 150.0, 420.0) { let (a, b) = round(q, 45.0); let (_, p) = q.from(a, b, 18.0, 160.0); s.shot("grinder", Put { gain: p.gain * 0.30, rate: 1.0, send: 0.9, ..p }, 0.0, Bus::Town); }
        // plates and cutlery through the open windows, at the hours when Barcelona eats
        if ((13.8..15.5).contains(&h) || (20.8..22.8).contains(&h)) && q.walls[2] > 0.25 && q.due("plates", 5.0, 19.0) { let left = q.r() < 0.5; let d = q.walls[if left { 0 } else { 1 }].min(16.0) * if left { -1.0 } else { 1.0 }; let a = j(q, 24.0); let [fx, fz] = q.fwd; let (_, p) = q.from(x - fz * d + fx * a, z + fx * d + fz * a, 5.0, 45.0); let r = 0.92 + 0.16 * q.r(); s.shot("plates", Put { gain: p.gain * 0.16, rate: r, low: p.low.min(5200.0), send: 0.4, ..p }, 0.0, Bus::Town); }
        if q.due("horn", 30.0, 100.0) { if let Some(c) = self.life.cars.iter().find(|c| c.v < 0.2 && !c.deep() && KINDS[c.kind].id != "cyclist" && (10.0..80.0).contains(&(c.x - x).hypot(c.z - z))) { let (_, p) = q.from(c.x, c.z, 7.0, 110.0); let r = 0.9 + 0.25 * hash(c.id as i32, 8); let two = q.r() < 0.4; for k in 0..1 + two as i32 { s.shot("horn", Put { gain: p.gain * 0.3, rate: r, send: 0.5, ..p }, k as f32 * 0.5, Bus::Town); } } }
        let shops = self.week.shops > 0.2 && !self.week.free; let opens = (8.5..10.5).contains(&h); let shuts = (13.4..14.6).contains(&h) || (20.0..21.2).contains(&h); if shops && (opens || shuts) && q.walls[2] > 0.25 && q.due("shutter", 18.0, 60.0) { let left = q.r() < 0.5; let d = q.walls[if left { 0 } else { 1 }].min(20.0) * if left { -1.0 } else { 1.0 }; let a = 6.0 + 20.0 * q.r(); let [fx, fz] = q.fwd; let (_, p) = q.from(x - fz * d + fx * a, z + fx * d + fz * a, 6.0, 80.0); let r = 0.9 + 0.2 * q.r(); s.shot(if opens { "shutter0" } else { "shutter1" }, Put { gain: p.gain * 0.38, rate: r, send: 0.45, ..p }, 0.0, Bus::Town); }
        if wet > 0.3 && q.walls[2] > 0.15 && q.due("drip", 0.12, 0.8) { let left = q.r() < 0.5; let d = q.walls[if left { 0 } else { 1 }]; if d < 14.0 { let d = (d - 0.4 - q.r()).max(1.5) * if left { -1.0 } else { 1.0 }; let a = j(q, 14.0); let [fx, fz] = q.fwd; let (_, p) = q.from(x - fz * d + fx * a, z + fx * d + fz * a, 3.0, 22.0); let r = 0.8 + 0.45 * q.r(); let g = (0.12 + 0.18 * q.r()) * wet; s.shot("drip", Put { gain: p.gain * g, rate: r, send: 0.35, ..p }, 0.0, Bus::Town); } }
        if q.far.is_none() && q.due("far", 70.0, 190.0) { q.far = Some((q.t, q.r() * 6.28)); } if let Some((t0, a)) = q.far { let u = (q.t - t0) / 26.0; if u < 1.0 { s.bed(6, "siren", Put::at((std::f32::consts::PI * u).sin().powi(2) * 0.05 * (0.6 + 0.4 * (q.t * 1.3).sin())).rate(0.97 - u * 0.05).low(1000.0 - 250.0 * (u * 6.28).cos()).pan((a + u * 1.6).sin() * 0.7).send(1.2), 0.4); } else { q.far = None; } }
    }
    /// The churches keep the hour of the game: one to four small strokes for the quarters, then the hour on the great bell.
    fn bells(&self, q: &mut Ears, s: &mut crate::sound::Sound, out: f32) {
        let k = (self.clock.t / 900.0).floor() as i64; let was = q.quarter.replace(k); if was != Some(k - 1) || self.deep.is_some() || self.film.is_some() { return; } let h = self.week.h; let i = { let i = ((h * 4.0).round() as i64).rem_euclid(4); if i == 0 { 4 } else { i } }; let hour = if i == 4 && (7.0..23.6).contains(&h) { let n = (h.round() as i64 + 11).rem_euclid(12) + 1; n } else { 0 };
        let mut heard = 0; for (n, c) in CHURCHES.iter().enumerate() { let [x, z] = crate::folk::project(c[0], c[1]); let (d, p) = if n == 0 { q.from(x, z, 55.0, 900.0) } else { q.from(x, z, 40.0, 420.0) }; if d > if n == 0 { 900.0 } else { 420.0 } || heard > 1 { continue; } heard += 1; let base = Put { gain: p.gain * out, low: p.low.max(1400.0), send: 0.45, ..p }; let pitch = if n == 0 { 0.94 } else { 0.9 + 0.35 * hash(n as i32, 6) }; let mut t = 0.1 + n as f32 * 1.7; for _ in 0..i { s.shot("church", Put { gain: base.gain * 0.45, rate: pitch * 1.2, ..base }, t, Bus::Town); t += 1.1; } t += 1.3; for _ in 0..hour { s.shot(if n == 0 { "cathedral" } else { "church" }, Put { gain: base.gain * 0.8, rate: if n == 0 { 1.0 } else { pitch * 0.8 }, ..base }, t, Bus::Town); t += if n == 0 { 3.0 } else { 2.0 }; } }
    }

    // ---------- music
    /// How far the pigeon has left the roofs behind, where it will be in a second and a half, and how steeply it goes: the music follows before one arrives.
    pub fn aloft(&self) -> [f32; 2] { if self.mode != Mode::Fly || self.film.is_some() { return [0.0; 2]; } let b = &self.bird; let rise = if b.sits { 0.0 } else { b.v * b.gamma.sin() }; let k = clamp((b.p.y - self.land.height(b.p.x, b.p.z) + rise * 1.5 - 35.0) / 90.0, 0.0, 1.0); [k * k * (3.0 - 2.0 * k), rise / 9.0] }
    /// One music at a time: the film's, the radio of the car, a party in the square, or whatever the hour and the player's haste call for.
    fn band(&mut self, q: &mut Ears, s: &mut crate::sound::Sound, dt: f32, out: f32) {
        let e = self.cam.pos; let w = self.week; let event = |id: &dyn Fn(u8) -> bool| self.folk.events.iter().filter(|v| id(v.id)).map(|v| (((v.at[0] - e.x).hypot(v.at[1] - e.z)), v.at)).min_by(|a, b| a.0.total_cmp(&b.0));
        // buskers and beats in the street sound where they are
        let busk = if out > 0.0 { event(&|id| id == on::BUSKER) } else { None }; let mut street = 0.0f32; if let Some((d, at)) = busk { let (_, p) = q.from(at[0], at[1], 9.0, 85.0); if d < 85.0 { street = street.max(p.gain); let f = if w.violin { "../sound/beat.ogg" } else { "../sound/violin.ogg" }; let live = self.fun.play.is_none(); s.play(f, 0.0, true, Ear::Stage, Put { gain: if live { p.gain * 0.62 * out } else { 0.0 }, low: p.low.max(1500.0), pan: p.pan * 0.8, send: 0.35, rate: 1.0 }, 0.25); } }
        let party = if out > 0.0 { event(&|id| matches!(id, on::PARTY | on::CONCERT | on::SWING | on::BARCA | on::FIRE | on::GRAPES)) } else { None }; if let Some((d, at)) = party { let (_, p) = q.from(at[0], at[1], 16.0, 150.0); if d < 150.0 { street = street.max(p.gain * 1.2); if !s.play("radio/music/dancing.mp3", 0.0, true, Ear::Stage, Put { gain: p.gain * 0.60 * out, low: clamp(16000.0 * (-d / 38.0).exp(), 320.0, 16000.0), pan: p.pan * 0.7, send: 0.45, rate: 1.0 }, 0.3) {} } }
        if self.film.is_some() { s.play("radio/music/night-driving.mp3", 0.0, true, Ear::Plain, Put::at(0.55).send(0.0), 0.5); s.score(0.0, 0.0, 0); return; }
        let [high, lean] = self.aloft(); s.sky(high, lean); s.year(self.year.now()); if high > 0.01 && q.show.what != 0 { q.show.what = 0; q.show.left = 90.0; } // and the band is there to give way
        // how much goes on: speed, haste, a dare or an errand under way, the air beneath
        let v = match self.mode { Mode::Ride => 0.20 + clamp(self.bike.v.abs() / 11.0, 0.0, 1.0) * 0.55 + if self.bike.air > 0.15 { 0.12 } else { 0.0 }, Mode::Foot => if self.deep.is_some() { 0.10 + clamp(self.me.v / 5.0, 0.0, 1.0) * 0.3 } else { 0.06 + clamp(self.me.v / 5.5, 0.0, 1.0) * 0.5 }, Mode::Fly => 0.28 + clamp(self.bird.v / 26.0, 0.0, 1.0) * 0.45, Mode::Sail => 0.25 + clamp(self.car.v.abs() / 14.0, 0.0, 1.0) * 0.35, Mode::Drive => 0.3 + clamp(self.car.v.abs() / 22.0, 0.0, 1.0) * 0.5 }; let task = self.dare.is_some() || self.carry.as_ref().is_some_and(|c| c.has); q.chase = damp(q.chase, task as i32 as f32, 1.5, dt); q.heat = clamp(v + q.chase * 0.28, 0.0, 1.0);
        if self.mode == Mode::Drive && !q.radio.off { s.score(0.0, 0.0, 0); let r = &mut q.radio; r.hiss = (r.hiss - dt).max(0.0); if r.hiss > 0.0 { return; } let now = self.air_time(); let k = r.at; if r.on.is_none() { r.on = r.playing(k, now); } if let Some((id, from)) = r.on.clone() { let Some(t) = r.tracks.get(&id) else { return }; let talk = t.artist.is_empty(); let open = if self.car.v.abs() > 18.0 { 1.12 } else { 1.0 }; if !s.play(&t.file, from as f32, false, Ear::Car, Put::at(if talk { 0.62 } else { 0.46 } * open).send(0.0), 0.12) { let past = r.playing(k, now).filter(|n| n.0 == id).map_or(0.0, |n| t.secs - n.1); r.skip[k] += past.clamp(0.0, 20.0) + 0.02; r.on = r.playing(k, now).map(|n| if n.1 < 4.0 { (n.0, 0.0) } else { n }); } } return; }
        q.radio.on = None; let busy = self.talk.is_some() || self.fun.play.is_some(); let still = 1.0 - clamp(street * 2.2, 0.0, 1.0); let p = &mut q.show; p.left -= dt; if q.heat > 0.62 && p.what != 0 { p.what = 0; p.left = 70.0; } // haste brings the band back
        if self.visit.room.as_ref().is_some_and(|r| r.club) { s.score(0.0, 0.0, 0); s.play("radio/music/dancing.mp3", 0.0, true, Ear::Plain, Put::at(0.62).send(0.25), 0.3); return; }
        if p.left < 0.0 { p.n += 1; (p.what, p.left) = match p.n % 6 { 1 | 3 | 5 => (0, 280.0), 4 => (2, 400.0), _ => (1, 25.0) }; if p.what == 2 { p.piece += 1; } } let mood = score::mood(w.h, self.deep.is_some(), self.wet(), self.clock.sunset());
        if busy { s.score(if self.talk.is_some() { 0.16 } else { 0.0 }, 0.05, mood); return; } let level = still * if self.me.on == Where::Room && self.mode == Mode::Foot { 0.7 } else { 1.0 };
        match p.what { 0 => s.score(0.62 * level, q.heat, mood), 2 => { s.score(0.0, 0.0, mood); let f = if !(7.0..21.0).contains(&w.h) { "1-jazz" } else { ["bach4", "oriental-bossa", "bach5", "bach6"][p.piece % 4] }; if !s.play(&format!("radio/music/{f}.mp3"), 0.0, false, Ear::Plain, Put::at(0.17 * level.max(0.02)).low(if self.deep.is_some() { 2600.0 } else { 20000.0 }).send(0.08), 1.6) { p.left = 0.0; } } _ => s.score(0.0, 0.0, mood) }
    }
    /// After `listen`: what the feet asked for while the ears were busy.
    pub fn tread(&mut self) { if self.ears.was_low > 0.0 { self.ears.was_low = 0.0; let v = self.me.v.abs(); self.footfall(clamp(0.38 + v * 0.13, 0.35, 1.15), 0.94 + clamp(v / 6.0, 0.0, 1.0) * 0.16); } }
}
