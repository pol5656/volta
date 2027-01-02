// The mixing desk. Everything heard goes through here: short sounds, loops, voices, tapes (music and radio) and the score that writes itself (score.rs).
// The game says each frame what sounds and where (ears.rs); a loop or a tape it no longer mentions fades away. The desk runs on the speaker's own thread, or, for the checks, writes a file.
// What has a place in the town (`Spot`) is heard from there with Steam Audio (steam.rs): the nearest and loudest each through the measured head, the rest together as a sound that is all round. Music, the radio, the signs of the game and the player's own wheels and feet have no place: they are heard as they were recorded.
use crate::score::Score;
use crate::world::hash;
use crate::steam::{Answer, Dome, Heard, Mouth, Rays, Steam, Town, Way, BACK, N, ROUND};
use glam::{Quat, Vec3};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Source};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, mpsc, Arc, Mutex};
use std::time::Duration;

pub const RATE: u32 = 48000;
const TAU: f32 = std::f32::consts::TAU;
/// Dots worked out at a time; whatever glides does so from one block to the next.
const B: usize = 64;

/// A sound held as numbers, one ear after the other.
pub struct Clip { rate: f32, ch: usize, n: usize, gain: f32, d: Vec<i16> }
impl Clip {
    pub fn of(rate: f32, v: &[f32]) -> Clip { Clip { rate, ch: 1, n: v.len(), gain: 1.0, d: v.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16).collect() } }
    #[inline] fn at(&self, c: usize, i: usize, k: f32, round: bool) -> f32 { let o = if self.ch > 1 { c * self.n } else { 0 }; let j = if i + 1 < self.n { i + 1 } else if round { 0 } else { i }; let (a, b) = (self.d[o + i] as f32, self.d[o + j] as f32); (a + (b - a) * k) * self.gain / 32768.0 }
}

/// Where a sound is. Head: nowhere, or with the player. At: a place in the town, and how many metres wide the thing is. Round: on all sides, or spread about one: the direction, and how much of the circle it takes.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Spot { Head, At(Vec3, f32), Round(Vec3, f32) }
/// How a sound is played: loudness, speed, the highest note let through (hertz), where it is, and how much of it the walls get. pan, left -1 to right 1, is for what has no place, and for all when there is no Steam Audio. face: which way it looks, if it sounds louder from the front.
#[derive(Clone, Copy)] pub struct Put { pub gain: f32, pub rate: f32, pub low: f32, pub pan: f32, pub send: f32, pub spot: Spot, pub face: Option<f32> }
impl Put { pub fn at(gain: f32) -> Put { Put { gain, rate: 1.0, low: 20000.0, pan: 0.0, send: 0.1, spot: Spot::Head, face: None } } pub fn round(self, to: Vec3, spread: f32) -> Put { Put { spot: Spot::Round(to, spread), ..self } } pub fn spot(self, spot: Spot) -> Put { Put { spot, ..self } } pub fn wide(self, w: f32) -> Put { Put { spot: if let Spot::At(p, _) = self.spot { Spot::At(p, w) } else { self.spot }, ..self } } pub fn loud(self, gain: f32) -> Put { Put { gain, ..self } } pub fn rate(self, rate: f32) -> Put { Put { rate, ..self } } pub fn low(self, low: f32) -> Put { Put { low, ..self } } pub fn pan(self, pan: f32) -> Put { Put { pan, ..self } } pub fn send(self, send: f32) -> Put { Put { send, ..self } } }
/// Which part of the desk: the town (with its echo), voices (the music makes way for them), and what belongs to the game and not to the street.
#[derive(Clone, Copy, PartialEq)] pub enum Bus { Town, Talk, Game }
/// The room the ears are in: seconds a sound takes to die, how loud the echo is, how dull; and the walls left and right: seconds there and back, loudness.
#[derive(Clone, Copy, PartialEq)] pub struct Space { pub t60: f32, pub wet: f32, pub damp: f32, pub slap: [[f32; 2]; 2], /** 1: out of doors, where the houses themselves answer */ pub open: f32 }
impl Default for Space { fn default() -> Space { Space { t60: 0.8, wet: 0.2, damp: 4500.0, slap: [[0.05, 0.0]; 2], open: 0.0 } } }
/// How a tape is heard: as it is, out of the speakers of a car, or from a stage across the square.
#[derive(Clone, Copy, PartialEq)] pub enum Ear { Plain, Car, Stage }

enum Msg { /** which, for the rays; 0 if it has no place */ Shot(u64, Arc<Clip>, Put, f32, Bus), Head(Vec3, Quat), Heard(Vec<(u64, Heard)>), Answer(Answer), Phones(bool), Loop(u64, Arc<Clip>, Put, f32), Space(Space), Tape(u32, Tape, Ear), Play(u32, Put, f32), Score(f32, f32, usize), Sky(f32, f32), Year(usize), Sting(u8, f32), Level(f32), Music(f32), Muffle(f32), Sweep }

struct Tape { it: Box<dyn Iterator<Item = f32> + Send>, ch: u16, rate: f32, k: f32, a: [f32; 2], b: [f32; 2], over: bool }
impl Tape {
    fn next(&mut self) -> [f32; 2] {
        self.k += self.rate / RATE as f32; while self.k >= 1.0 { self.k -= 1.0; self.a = self.b; let l = self.it.next(); self.over |= l.is_none(); let l = l.unwrap_or(0.0); let mut r = l; for c in 1..self.ch { let q = self.it.next().unwrap_or(0.0); if c == 1 { r = q; } } self.b = [l, r]; }
        [0, 1].map(|c| self.a[c] + (self.b[c] - self.a[c]) * self.k)
    }
}
struct Deck { id: u32, tape: Tape, ear: Ear, now: Ramp, to: Put, tau: f32, fresh: bool, age: f32, z: [[f32; 6]; 2], at: Place }
/// What a voice glides through: loudness of each ear and of the echo, speed, dullness.
#[derive(Clone, Copy, Default)] struct Ramp { l: f32, r: f32, s: f32, rate: f32, a: f32 }
impl Ramp {
    /// three: the place is worked out later, so the two ears get the same.
    fn of(p: &Put, three: bool) -> Ramp { let pan = if three && p.spot != Spot::Head { 0.0 } else { p.pan.clamp(-0.95, 0.95) }; Ramp { l: p.gain * (1.0 - pan).sqrt(), r: p.gain * (1.0 + pan).sqrt(), s: p.gain * p.send, rate: p.rate, a: pole(p.low) } }
    fn near(self, to: Ramp, k: f32) -> Ramp { let m = |a: f32, b: f32| a + (b - a) * k; Ramp { l: m(self.l, to.l), r: m(self.r, to.r), s: m(self.s, to.s), rate: m(self.rate, to.rate), a: m(self.a, to.a) } }
}
fn pole(hz: f32) -> f32 { if hz >= 19000.0 { 1.0 } else { 1.0 - (-TAU * hz.max(20.0) / RATE as f32).exp() } }

struct Voice { key: u64, clip: Arc<Clip>, pos: f64, now: Ramp, to: Ramp, tau: f32, wait: f32, bus: Bus, fresh: bool, z: [f32; 4], spot: Spot, at: Place }
impl Voice {
    /// The next dots, as up to four readers that start in different parts of a loop hear them, with its loudness; and what the walls get of it.
    fn draw(&mut self, dt: f32, ways: usize, out: &mut [[f32; N]; 4], send: &mut [f32; N]) {
        for o in out.iter_mut().take(ways) { *o = [0.0; N]; } if self.wait >= N as f32 { self.wait -= N as f32; return; } let from = self.wait.max(0.0) as usize; self.wait = 0.0; let was = self.now; self.now = was.near(self.to, 1.0 - (-dt / self.tau.max(0.005)).exp()); let (n, c, step) = (self.now, &self.clip, 1.0 / N as f32); let run = c.rate as f64 / RATE as f64 * n.rate.max(0.01) as f64; let looped = self.key != 0; let len = c.n as f64;
        for i in from..N { if self.pos >= len { if looped { self.pos %= len; } else { break; } } let u = i as f32 * step; let (g, s) = (was.l + (n.l - was.l) * u, was.s + (n.s - was.s) * u); let mut sum = 0.0;
            for w in 0..ways { let mut p = self.pos + len * if ways == 1 { 0.0 } else if c.ch > 1 { (w / 2) as f64 * 0.5 } else { w as f64 * 0.25 }; if p >= len { p -= len; } let (j, k) = (p as usize, p.fract() as f32); let mut x = if ways > 1 { c.at(if c.ch > 1 { w % 2 } else { 0 }, j, k, looped) } else if c.ch > 1 { (c.at(0, j, k, looped) + c.at(1, j, k, looped)) * 0.6 } else { c.at(0, j, k, looped) }; if n.a < 0.999 { let (a, b) = if ways > 1 { (w, w) } else { (0, 2) }; self.z[a] += (x - self.z[a]) * n.a; x = self.z[a]; if a != b { self.z[b] += (x - self.z[b]) * n.a; x = self.z[b]; } } out[w][i] = x * g; sum += x; }
            send[i] += sum / ways as f32 * s; self.pos += run; }
    }
}
/// What the desk remembers of a sound that has a place: where it is by now, what stands in between, its way to the ear, and whether it goes through the head by itself (1) or with the rest (0).
struct Place { id: u64, p: Vec3, know: bool, now: Heard, to: Heard, age: f32, ways: Vec<Way>, near: f32, near_to: f32 }
impl Place { fn new(id: u64, spot: Spot, know: bool) -> Place { Place { id, p: if let Spot::At(p, _) = spot { p } else { Vec3::ZERO }, know, now: Heard::CLEAR, to: Heard::CLEAR, age: 0.0, ways: Vec::new(), near: -1.0, near_to: 0.0 } } }

/// The part of the desk that knows where things are. What comes out: the town, the voices, and the music that is played in the street.
struct Scape { ways: Vec<Way>, dome: Dome, /** the head: where it is and how it is turned, now and next */ at: [Vec3; 2], head: [Quat; 2], out: [[[f32; N]; 2]; 3], send: [f32; N], /** what the houses get, a little late */ shout: [f32; N], round: [[f32; N]; ROUND], answer: Option<Answer>, phones: bool, turn: usize, /** the rays must not go while their answer is being used */ _back: Arc<Mutex<Rays>> }
/// Sounds that have the head to themselves.
const CLOSE: usize = 16;
/// How loud the answer of the houses is, beside what comes straight.
const ANSWER: f32 = 1.0;
impl Scape {
    fn new(s: &Arc<Steam>, back: Arc<Mutex<Rays>>) -> Result<Scape, String> { Ok(Scape { ways: (0..72).map(|_| Way::new(s)).collect::<Result<_, _>>()?, dome: Dome::new(s)?, at: [Vec3::ZERO; 2], head: [Quat::IDENTITY; 2], out: [[[0.0; N]; 2]; 3], send: [0.0; N], shout: [0.0; N], round: [[0.0; N]; ROUND], answer: None, phones: true, turn: 0, _back: back }) }
    fn free(&mut self, l: &mut Vec<Way>) { for mut w in l.drain(..) { w.reset(); self.ways.push(w); } }
    /// A new stretch: the head moves on, and nothing has been heard yet.
    fn open(&mut self) { let [a, b] = &mut self.at; *a = if a.distance(*b) > 12.0 { *b } else { a.lerp(*b, 0.3) }; self.head[0] = self.head[0].slerp(self.head[1], 0.3).normalize(); self.out = [[[0.0; N]; 2]; 3]; self.send = [0.0; N]; self.round = [[0.0; N]; ROUND]; }
    /// One sound, from its place to the ears. k: which of the outputs.
    fn lay(&mut self, a: &mut Place, spot: Spot, x: &[[f32; N]; 4], k: usize) {
        let n = if matches!(spot, Spot::Round(..)) { 4 } else { 1 }; if a.ways.len() != n { let mut l = std::mem::take(&mut a.ways); self.free(&mut l); while l.len() < n { let Some(w) = self.ways.pop() else { break }; l.push(w); } a.ways = l; }
        match spot {
            Spot::Head => {}
            Spot::Round(to, spread) => for (i, (w, x)) in a.ways.iter_mut().zip(x).enumerate() { let turn = [-0.25, 0.25, 0.75, -0.75][i] * spread * std::f32::consts::PI; w.place(Quat::from_rotation_y(-turn) * to.normalize_or(Vec3::NEG_Z), &x.map(|v| v * 0.62), &mut self.round); },
            Spot::At(p, wide) => {
                a.p = if a.p.distance(p) > 12.0 { p } else { a.p.lerp(p, 0.12) }; let g = |a: f32, b: f32| a + (b - a) * 0.15; a.now = Heard { seen: g(a.now.seen, a.to.seen), through: std::array::from_fn(|i| g(a.now.through[i], a.to.through[i])), face: g(a.now.face, a.to.face) };
                let Some(w) = a.ways.first_mut() else { for c in 0..2 { for i in 0..N { self.out[k][c][i] += x[0][i]; } } return }; let d = a.p - self.at[0]; let far = d.length(); let d = if far > 0.05 { d / far } else { self.head[0] * Vec3::NEG_Z }; let mut y = [0.0; N]; w.travel(far.min(150.0), a.now.seen, a.now.through, &x[0], &mut y);
                let own = self.head[0].inverse() * d; if a.near < 0.0 { a.near = a.near_to; } let was = a.near; a.near += (a.near_to - was).clamp(-0.08, 0.08); let now = a.near; let mut part = [0.0; N]; let share = |i: usize| was + (now - was) * i as f32 / N as f32;
                if was.max(now) > 0.0 { for i in 0..N { part[i] = y[i] * share(i) * a.now.face; } if self.phones { let mut o = [[0.0; N]; 2]; w.hear(own, (far / wide.max(0.3)).clamp(0.3, 1.0), &part, &mut o); for c in 0..2 { for i in 0..N { self.out[k][c][i] += o[c][i] * 1.16; } } } else { let pan = own.x * 0.86 * (far / wide.max(0.3)).min(1.0); let g = [(1.0 - pan).sqrt(), (1.0 + pan).sqrt()]; for c in 0..2 { for i in 0..N { self.out[k][c][i] += part[i] * g[c]; } } } }
                if was.min(now) < 1.0 { for i in 0..N { part[i] = y[i] * (1.0 - share(i)) * a.now.face; } w.place(d, &part, &mut self.round); }
            }
        }
    }
    /// The end of it: the houses answer, and all that is round the head is heard at once.
    fn close(&mut self) { if let Some(a) = &self.answer { let mut o = [[0.0; N]; BACK]; self.dome.answer(a, &self.shout, &mut o); for c in 0..BACK { for i in 0..N { self.round[c][i] += o[c][i] * ANSWER; } } } let mut o = [[0.0; N]; 2]; self.dome.hear(self.head[0], self.phones, &mut self.round, &mut o); for c in 0..2 { for i in 0..N { self.out[0][c][i] += o[c][i]; } } }
}
/// Eight delays that feed each other: the tail of a room. And one long memory of what was sent, read twice, for the walls on either side.
struct Echo { line: [Vec<f32>; 8], at: usize, dull: [f32; 8], hp: [f32; 2], mem: Vec<f32>, m: usize, now: Space, to: Space, sz: [f32; 2] }
const LINES: [usize; 8] = [1433, 1601, 1867, 2053, 2251, 2399, 2617, 2797];
impl Echo {
    fn new() -> Echo { Echo { line: LINES.map(|n| vec![0.0; n]), at: 0, dull: [0.0; 8], hp: [0.0; 2], mem: vec![0.0; 24000], m: 0, now: Space::default(), to: Space::default(), sz: [0.0; 2] } }
    fn block(&mut self, send: &[f32; B], out: &mut [[f32; 2]; B]) {
        let k = 0.012; let (n, t) = (&mut self.now, &self.to); n.t60 += (t.t60 - n.t60) * k; n.wet += (t.wet - n.wet) * k; n.damp += (t.damp - n.damp) * k; n.open += (t.open - n.open) * k; for i in 0..2 { for j in 0..2 { n.slap[i][j] += (t.slap[i][j] - n.slap[i][j]) * k; } }
        let fb: [f32; 8] = std::array::from_fn(|i| 10f32.powf(-3.0 * LINES[i] as f32 / (n.t60.max(0.1) * RATE as f32))); let a = pole(n.damp); let hz = pole(140.0); let sa = pole(2400.0);
        for (x, o) in send.iter().zip(out.iter_mut()) {
            self.hp[0] += (x - self.hp[0]) * hz; let x = x - self.hp[0];
            let mut v = [0.0f32; 8]; for i in 0..8 { let q = self.line[i][self.at % LINES[i]]; self.dull[i] += (q - self.dull[i]) * a; v[i] = self.dull[i] * fb[i]; } let sum: f32 = v.iter().sum::<f32>() * 0.25;
            for i in 0..8 { self.line[i][self.at % LINES[i]] = v[i] - sum + if i % 2 == 0 { x } else { -x } * 0.35 + 1e-20; } self.at = (self.at + 1) % (1 << 40);
            o[0] += (v[0] - v[2] + v[4] + v[6]) * n.wet; o[1] += (v[1] + v[3] - v[5] + v[7]) * n.wet;
            self.mem[self.m] = x; let len = self.mem.len(); for i in 0..2 { let d = (n.slap[i][0] * RATE as f32).clamp(1.0, len as f32 - 2.0); let (w, f) = (d as usize, d.fract()); let g = |k: usize| self.mem[(self.m + len - k) % len]; let q = g(w) * (1.0 - f) + g(w + 1) * f; self.sz[i] += (q - self.sz[i]) * sa; let q = self.sz[i] * n.slap[i][1]; o[i] += q; o[1 - i] += q * 0.35; } self.m = (self.m + 1) % len;
        }
    }
}

/// The part that runs with the speaker.
struct Desk { rx: mpsc::Receiver<Msg>, over: Arc<AtomicU64>, voices: Vec<Voice>, decks: Vec<Deck>, echo: Echo, /** the room the players of band.rs sit in, wherever the ears are */ hall: Echo, score: Score, scape: Option<Box<Scape>>, level: [f32; 2], /** the music alone */ loud: [f32; 2], muffle: [f32; 2], mz: [f32; 2], talk: f32, limit: f32, out: [[f32; 2]; B], at: usize }
impl Desk {
    fn new(rx: mpsc::Receiver<Msg>, over: Arc<AtomicU64>, level: f32, scape: Option<Box<Scape>>) -> Desk { Desk { rx, over, voices: Vec::with_capacity(96), decks: Vec::new(), echo: Echo::new(), hall: { let s = Space { t60: 2.3, wet: 0.34, damp: 4600.0, slap: [[0.03, 0.0]; 2], open: 0.0 }; Echo { now: s, to: s, ..Echo::new() } }, score: Score::new(), scape, level: [level; 2], loud: [1.0; 2], muffle: [20000.0; 2], mz: [0.0; 2], talk: 0.0, limit: 0.0, out: [[0.0; 2]; B], at: 2 * B } }
    fn read(&mut self) {
        let three = self.scape.is_some(); while let Ok(m) = self.rx.try_recv() { match m {
            Msg::Shot(id, clip, p, wait, bus) => if self.voices.iter().filter(|v| v.key == 0 && v.wait <= 0.0).count() < 56 || wait > 0.0 || bus != Bus::Town { let r = Ramp::of(&p, three); self.voices.push(Voice { key: 0, clip, pos: 0.0, now: r, to: r, tau: 0.1, wait: wait * RATE as f32, bus, fresh: true, z: [0.0; 4], spot: p.spot, at: Place::new(id, p.spot, id == 0) }); }
            Msg::Loop(key, clip, p, tau) => { let to = Ramp::of(&p, three); if let Some(v) = self.voices.iter_mut().find(|v| v.key == key && Arc::ptr_eq(&v.clip, &clip)) { v.to = to; v.tau = tau; v.fresh = true; v.spot = p.spot; } else if p.gain > 0.0005 { let pos = hash((key & 0xffff) as i32, self.voices.len() as i32) as f64 * (clip.n - 1) as f64; self.voices.push(Voice { key, clip, pos, now: Ramp { l: 0.0, r: 0.0, s: 0.0, ..to }, to, tau, wait: 0.0, bus: Bus::Town, fresh: true, z: [0.0; 4], spot: p.spot, at: Place::new(key, p.spot, true) }); } }
            Msg::Head(at, q) => if let Some(h) = &mut self.scape { h.at[1] = at; h.head[1] = q; }, Msg::Answer(a) => if let Some(h) = &mut self.scape { h.answer = Some(a); }, Msg::Phones(on) => if let Some(h) = &mut self.scape { h.phones = on; },
            Msg::Heard(l) => for (id, h) in l { for a in self.voices.iter_mut().map(|v| &mut v.at).chain(self.decks.iter_mut().map(|d| &mut d.at)).filter(|a| a.id == id) { if !a.know { a.now = h; a.know = true; } a.to = h; } },
            Msg::Space(s) => self.echo.to = s, Msg::Level(v) => self.level[1] = v, Msg::Music(v) => self.loud[1] = v, Msg::Muffle(v) => self.muffle[1] = v,
            Msg::Tape(id, tape, ear) => self.decks.push(Deck { id, tape, ear, now: Ramp::default(), to: Put::at(0.0), tau: 0.5, fresh: true, age: 0.0, z: [[0.0; 6]; 2], at: Place::new(1 << 62 | id as u64, Spot::Head, true) }),
            Msg::Play(id, p, tau) => if let Some(d) = self.decks.iter_mut().find(|d| d.id == id) { d.to = p; d.tau = tau; d.fresh = true; }
            Msg::Score(on, heat, mood) => self.score.ask(on, heat, mood), Msg::Sky(high, lean) => self.score.sky(high, lean), Msg::Year(k) => self.score.year(k), Msg::Sting(k, v) => self.score.sting(k, v),
            Msg::Sweep => { for v in self.voices.iter_mut().filter(|v| v.key != 0) { if !v.fresh { v.to = Ramp { l: 0.0, r: 0.0, s: 0.0, ..v.to }; v.tau = v.tau.min(0.3); } v.fresh = false; } for d in &mut self.decks { if !d.fresh { d.to.gain = 0.0; } d.fresh = false; } }
        } }
    }
    /// What has a place, worked out a longer stretch at a time; `block` hands it on in four parts.
    fn spread(&mut self) {
        let Some(h) = &mut self.scape else { return }; h.open(); let dt = N as f32 / RATE as f32; let mut x = [[0.0; N]; 4]; let mut l: Vec<(f32, u64)> = Vec::with_capacity(64);
        // whoever speaks and whatever is loudest goes through the head by itself; those who did so already have a little start
        for (a, g, talk) in self.voices.iter().filter(|v| matches!(v.spot, Spot::At(..)) && v.wait <= 0.0).map(|v| (&v.at, v.now.l.max(v.to.l), v.bus == Bus::Talk)).chain(self.decks.iter().filter(|d| matches!(d.to.spot, Spot::At(..))).map(|d| (&d.at, d.now.l * 2.0, false))) { l.push((if talk { 99.0 } else { g * (0.3 + 0.7 * a.now.seen) * if a.near > 0.5 { 1.4 } else { 1.0 } }, a as *const Place as u64)); } l.sort_by(|a, b| b.0.total_cmp(&a.0)); l.truncate(CLOSE); let near = |a: &Place, phones: bool| (!phones || l.iter().any(|q| q.1 == a as *const Place as u64)) as i32 as f32;
        for v in &mut self.voices { if v.spot == Spot::Head { continue; } v.at.age += dt; if !v.at.know { if v.at.age < 0.04 { continue; } v.at.know = true; } v.at.near_to = near(&v.at, h.phones); let ways = if matches!(v.spot, Spot::Round(..)) { 4 } else { 1 }; let mut send = [0.0; N]; v.draw(dt, ways, &mut x, &mut send); let s = 0.45 + 0.55 * v.at.now.seen; for i in 0..N { h.send[i] += send[i] * s; } h.lay(&mut v.at, v.spot, &x, (v.bus == Bus::Talk) as usize); }
        for d in &mut self.decks { if !matches!(d.to.spot, Spot::At(..)) { continue; } let was = d.now; d.now = was.near(Ramp::of(&d.to, true), 1.0 - (-dt / d.tau.max(0.01)).exp()); if d.now.l < 0.0001 && d.to.gain < 0.0001 && !d.fresh { continue; } let (h1, l1, a) = (pole(60.0), pole(9000.0), pole(d.to.low)); d.at.near_to = near(&d.at, h.phones); let s = 0.45 + 0.55 * d.at.now.seen;
            for i in 0..N { let q = d.tape.next(); let mut q = (q[0] + q[1]) * 0.5; let z = &mut d.z[0]; z[0] += (q - z[0]) * h1; q -= z[0]; z[1] += (q - z[1]) * l1; z[2] += (z[1] - z[2]) * a; z[3] += (z[2] - z[3]) * a; q = if a > 0.999 { z[1] } else { z[3] }; let u = i as f32 / N as f32; x[0][i] = q * (was.l + (d.now.l - was.l) * u); h.send[i] += q * (was.s + (d.now.s - was.s) * u) * s; } h.lay(&mut d.at, d.to.spot, &x, 2); if d.tape.over { self.over.fetch_or(1 << (d.id % 64), Relaxed); } }
        h.close();
    }
    fn block(&mut self) {
        self.read(); let three = self.scape.is_some(); let turn = self.scape.as_mut().map_or(0, |h| { let t = h.turn; h.turn = (t + 1) % (N / B); t }); if turn == 0 { self.spread(); } let dt = B as f32 / RATE as f32; let mut town = [[0.0f32; 2]; B]; let mut game = [[0.0f32; 2]; B]; let mut talk = [[0.0f32; 2]; B]; let mut music = [[0.0f32; 2]; B]; let mut send = [0.0f32; B]; /* music goes to the room, and not to the houses */ let mut soft = [0.0f32; B];
        for v in &mut self.voices {
            if three && v.spot != Spot::Head { continue; } if v.wait >= B as f32 { v.wait -= B as f32; continue; } let from = v.wait.max(0.0) as usize; v.wait = 0.0; let was = v.now; v.now = was.near(v.to, 1.0 - (-dt / v.tau.max(0.005)).exp()); let (n, step) = (v.now, 1.0 / B as f32); let run = v.clip.rate as f64 / RATE as f64 * v.now.rate.max(0.01) as f64; let looped = v.key != 0; let two = v.clip.ch > 1; let len = v.clip.n as f64; let out = match v.bus { Bus::Town => &mut town, Bus::Talk => &mut talk, Bus::Game => &mut game };
            for i in from..B { if v.pos >= len { if looped { v.pos %= len; } else { break; } } let (j, k) = (v.pos as usize, v.pos.fract() as f32); v.pos += run; let u = i as f32 * step; let mut x = [v.clip.at(0, j, k, looped), 0.0]; x[1] = if two { v.clip.at(1, j, k, looped) } else { x[0] };
                if n.a < 0.999 { for c in 0..if two { 2 } else { 1 } { v.z[c] += (x[c] - v.z[c]) * n.a; v.z[c + 2] += (v.z[c] - v.z[c + 2]) * n.a; x[c] = v.z[c + 2]; } if !two { x[1] = x[0]; } }
                out[i][0] += x[0] * (was.l + (n.l - was.l) * u); out[i][1] += x[1] * (was.r + (n.r - was.r) * u); send[i] += (x[0] + x[1]) * 0.5 * (was.s + (n.s - was.s) * u); }
        }
        let stays = |v: &Voice| if v.key == 0 { v.pos < v.clip.n as f64 } else { v.fresh || v.to.l + v.to.r > 0.0 || v.now.l + v.now.r > 0.0003 }; if let Some(h) = &mut self.scape { for v in self.voices.iter_mut().filter(|v| !stays(v)) { h.free(&mut v.at.ways); } } self.voices.retain(stays);
        for d in &mut self.decks {
            d.age += dt; if three && d.to.spot != Spot::Head { continue; } let was = d.now; d.now = was.near(Ramp::of(&d.to, three), 1.0 - (-dt / d.tau.max(0.01)).exp()); if d.now.l + d.now.r < 0.0002 && d.to.gain < 0.0001 && !d.fresh { continue; } let a = pole(d.to.low); let (h1, l1) = match d.ear { Ear::Car => (pole(120.0), pole(6800.0)), Ear::Stage => (pole(60.0), pole(9000.0)), Ear::Plain => (0.0, 1.0) };
            for i in 0..B { let mut x = d.tape.next(); let u = i as f32 / B as f32; if d.ear != Ear::Plain { let mid = (x[0] + x[1]) * 0.5; let w = if d.ear == Ear::Car { 0.55 } else { 0.25 }; for c in 0..2 { let z = &mut d.z[c]; let mut q = mid + (x[c] - mid) * w; z[0] += (q - z[0]) * h1; q -= z[0]; z[1] += (q - z[1]) * l1; q = z[1]; x[c] = if d.ear == Ear::Car { (q * 1.7).tanh() * 0.72 } else { q }; } }
                for c in 0..2 { let z = &mut d.z[c]; z[2] += (x[c] - z[2]) * a; z[3] += (z[2] - z[3]) * a; x[c] = if a > 0.999 { x[c] } else { z[3] }; }
                music[i][0] += x[0] * (was.l + (d.now.l - was.l) * u); music[i][1] += x[1] * (was.r + (d.now.r - was.r) * u); soft[i] += (x[0] + x[1]) * 0.5 * d.now.s; }
            if d.tape.over { self.over.fetch_or(1 << (d.id % 64), Relaxed); }
        }
        let stays = |d: &Deck| !d.tape.over && (d.fresh || d.age < 1.0 || d.to.gain > 0.0 || d.now.l + d.now.r > 0.0002); if let Some(h) = &mut self.scape { for d in self.decks.iter_mut().filter(|d| !stays(d)) { h.free(&mut d.at.ways); } } self.decks.retain(stays);
        // out of doors most of the echo is the houses' own
        if let Some(h) = &mut self.scape { let open = if h.answer.is_some() { self.echo.now.open } else { 0.0 }; let o = turn * B; for i in 0..B { let x = send[i] + h.send[o + i]; h.shout[o + i] = x * open; send[i] = x * (1.0 - 0.8 * open); for c in 0..2 { town[i][c] += h.out[0][c][o + i]; talk[i][c] += h.out[1][c][o + i]; music[i][c] += h.out[2][c][o + i]; } } } for i in 0..B { send[i] += soft[i]; }
        let mut hall = [0.0f32; B]; self.score.block(&mut music, &mut send, &mut hall, &mut game); self.hall.block(&hall, &mut music); self.echo.block(&send, &mut town);
        self.level[0] += (self.level[1] - self.level[0]) * 0.02; self.loud[0] += (self.loud[1] - self.loud[0]) * 0.02; self.muffle[0] += (self.muffle[1] - self.muffle[0]) * 0.02; let ma = pole(self.muffle[0]);
        for i in 0..B {
            // music steps back while somebody speaks
            let s = talk[i][0].abs().max(talk[i][1].abs()); self.talk += (s - self.talk) * if s > self.talk { 0.004 } else { 0.00004 }; let duck = 1.0 - 0.55 * (self.talk * 9.0).min(1.0); let mut o = [0.0; 2];
            for c in 0..2 { self.mz[c] += (town[i][c] - self.mz[c]) * ma; o[c] = (if ma > 0.999 { town[i][c] } else { self.mz[c] }) + talk[i][c] + game[i][c] + music[i][c] * duck * self.loud[0]; }
            // nothing goes over the top: loud moments press the rest down for a tenth of a second
            let top = o[0].abs().max(o[1].abs()); self.limit = if top > self.limit { self.limit + (top - self.limit) * 0.2 } else { self.limit * 0.9998 }; let g = if self.limit > 0.7 { 0.7 / self.limit } else { 1.0 } * self.level[0]; self.out[i] = o.map(|v| { let v = v * g; if v.abs() > 0.8 { v.signum() * (0.8 + 0.2 * ((v.abs() - 0.8) * 5.0).tanh()) } else { v } });
        }
    }
}
impl Iterator for Desk { type Item = f32; fn next(&mut self) -> Option<f32> { if self.at >= 2 * B { self.block(); self.at = 0; } let v = self.out[self.at / 2][self.at % 2]; self.at += 1; Some(v) } }
impl Source for Desk { fn current_frame_len(&self) -> Option<usize> { None } fn channels(&self) -> u16 { 2 } fn sample_rate(&self) -> u32 { RATE } fn total_duration(&self) -> Option<Duration> { None } }

// ---------- voices
/// Whose throat it is: how high, how quick, how much the pitch moves.
#[derive(Clone, Copy)] pub struct Throat { pub base: f32, pub pace: f32, pub lively: f32, pub seed: i32 }
impl Throat { pub fn of(she: bool, age: u8, seed: i32) -> Throat { let h = |k| hash(seed, k); let old = (age as f32 - 60.0).max(0.0) / 30.0; let base = if age < 13 { 290.0 } else if she { 205.0 } else { 118.0 } * (0.84 + 0.34 * h(811)); Throat { base: base * if she { 1.0 - old * 0.1 } else { 1.0 + old * 0.12 }, pace: 0.92 + 0.22 * h(812) - old * 0.12, lively: 0.75 + 0.6 * h(813), seed } } }
#[derive(Clone, Copy, PartialEq, Debug)] enum End { Falls, Goes, Asks, Wonders, Calls, Trails }
/// The phrases of a line: how many syllables in each word, which of them is stressed, and how the phrase ends.
fn phrases(text: &str) -> Vec<(Vec<(usize, usize)>, End)> {
    const ASK: [&str; 27] = ["què", "qui", "quan", "com", "on", "quina", "quin", "quants", "quantes", "qué", "quién", "cuándo", "cómo", "dónde", "cuál", "cuántos", "cuántas", "what", "who", "when", "how", "where", "which", "why", "whose", "per què", "de què"];
    let mut out = Vec::new(); let mut words: Vec<(usize, usize)> = Vec::new(); let mut word = String::new(); let mut asks = false; let l: Vec<char> = text.to_lowercase().chars().collect();
    let close = |word: &mut String, words: &mut Vec<(usize, usize)>, asks: &mut bool| {
        if word.is_empty() { return; } if words.len() < 2 && ASK.contains(&word.as_str()) { *asks = true; } let (mut n, mut mark, mut was) = (0usize, None, false);
        for c in word.chars() { let v = "aeiouàèéíòóúïüáyêô".contains(c) && !(c == 'y' && n == 0); if c.is_ascii_digit() { n += 2; was = false; continue; } if v && (!was || "íúïü".contains(c)) { n += 1; } if v && "àèéíòóúáêô".contains(c) { mark = Some(n - 1); } was = v; }
        let n = n.max(1); let tail = word.chars().last().is_some_and(|c| "aeiousn".contains(c)); words.push((n, mark.unwrap_or(if n > 1 && tail { n - 2 } else { n - 1 }))); word.clear();
    };
    for (i, c) in l.iter().enumerate() { if c.is_alphanumeric() || *c == '·' { word.push(*c); continue; } close(&mut word, &mut words, &mut asks); let next = l.get(i + 1).copied().unwrap_or(' ');
        let end = match c { '?' => Some(if asks { End::Wonders } else { End::Asks }), '!' => Some(End::Calls), '…' => Some(End::Trails), '.' if next == '.' => Some(End::Trails), '.' if !next.is_alphanumeric() => Some(End::Falls), ',' | ';' | ':' => Some(End::Goes), _ => None }; if let Some(e) = end { if !words.is_empty() { out.push((std::mem::take(&mut words), e)); } if e != End::Goes { asks = false; } } }
    close(&mut word, &mut words, &mut asks); if !words.is_empty() { out.push((words, End::Falls)); } out
}
/// A murmur without words, but with their tune: it climbs at the end of a question, jumps on what is stressed, falls at a full stop and sinks where the line trails off.
pub fn utter(text: &str, who: &Throat) -> Vec<f32> {
    const R: f32 = 44100.0; let mut all = phrases(text); let count = |p: &(Vec<(usize, usize)>, End)| p.0.iter().map(|w| w.0).sum::<usize>(); while all.len() > 2 && all.iter().map(count).sum::<usize>() > 40 { let k = all.len() - 2; all.remove(k); }
    let total: usize = all.iter().map(count).sum(); let pace = 5.2 * who.pace * (1.0 + (total as f32 / 60.0).min(0.25)); let mut out: Vec<f32> = Vec::new(); let (mut ph, mut l, mut at) = (0.0f32, 0.0f32, 0i32); let mut left = 46usize;
    for (words, end) in &all {
        let n: usize = words.iter().map(|w| w.0).sum(); let mut i = 0usize; let last = words.iter().rev().scan(n, |e, w| { *e -= w.0; Some(*e + w.1) }).next().unwrap_or(0); let quick = match end { End::Calls => 1.12, End::Trails => 0.84, _ => 1.0 }; let mut was: Option<f32> = None;
        for (syl, mark) in words { for s in 0..*syl {
            if left == 0 { break; } left -= 1; at += 1; let r = hash(who.seed, at * 7 + n as i32); let u = i as f32 / (n.max(2) - 1) as f32; let hit = s == *mark && (*syl > 1 || n < 3); let close = i + 1 == n; let after = i > last;
            // half tones above the speaker's middle: the line of the phrase, the stress, and a little chance
            let line = match end { End::Falls => 2.5 - 5.0 * u, End::Goes => 2.0 - 2.5 * u + if after || close { 3.0 } else { 0.0 }, End::Asks => 0.5 - 1.5 * u + if after || close { 5.0 } else { 0.0 }, End::Wonders => 5.0 - 6.5 * u.sqrt() + if close { 1.5 } else { 0.0 }, End::Calls => 4.0 - 3.0 * u + if i == last { 4.5 } else if after { -2.5 } else { 0.0 }, End::Trails => 0.5 - 2.5 * u };
            let slide = if !close { 0.0 } else { match end { End::Asks => 6.0, End::Wonders => 2.0, End::Goes => 1.5, End::Falls => -3.5, End::Calls => -3.0, End::Trails => -1.5 } }; let semi = (line + if hit { 2.4 } else { 0.0 }) * who.lively + (r - 0.5) * 2.6; let from = was.map_or(semi, |w| w + (semi - w) * 0.55); let to = semi + slide * who.lively; was = Some(to);
            let loud = match end { End::Calls => 1.25, End::Trails => 0.7, _ => 1.0 } * if hit { 1.15 } else { 0.9 } * if close && *end == End::Falls { 0.8 } else { 1.0 }; let secs = 1.0 / pace / quick * if hit { 1.12 } else { 0.95 } * if close { match end { End::Trails => 1.9, End::Calls | End::Asks => 1.35, _ => 1.2 } } else { 1.0 }; let len = (secs * R) as usize; let dull = 0.04 + 0.1 * r + if *end == End::Calls { 0.03 } else { 0.0 };
            for q in 0..len { let k = q as f32 / len as f32; let g = (k * 1.6).min(1.0); let f = who.base * 1.06 * 2f32.powf((from + (to - from) * g * g) / 12.0) * (1.0 + 0.006 * (out.len() as f32 / R * 34.0).sin()); ph = (ph + f / R).fract(); let e = (k * std::f32::consts::PI).sin(); l += ((ph * 2.0 - 1.0) * e * loud - l) * dull; out.push(l * 0.35); } i += 1;
        } }
        let rest = match end { End::Goes => 0.10, End::Trails => 0.34, _ => 0.20 }; out.extend(std::iter::repeat_n(0.0, (rest * R) as usize)); if left == 0 { break; }
    } out
}

/// One note, played by hand. kind: 0 a reed, as in a cobla; 1 a fiddle.
fn note(kind: u8, f: f32) -> Vec<f32> {
    let secs = [0.55, 0.75][kind as usize % 2]; let sin = |f: f32, t: f32| (t * f * TAU).sin(); (0..(secs * RATE as f32) as usize).map(|i| { let t = i as f32 / RATE as f32; let end = ((secs - t) * 14.0).min(1.0); if kind == 0 { let g = f * (1.0 + 0.004 * sin(5.5, t)); (1..9).map(|k| sin(g * k as f32, t) * [0.5, 0.7, 1.0, 0.8, 0.5, 0.35, 0.2, 0.12][k - 1]).sum::<f32>() * 0.10 * (t * 40.0).min(1.0) * end } else { let ph = f * t + 0.012 * f / 5.8 * sin(5.8, t) * (t * 4.0).min(1.0); (1..8).map(|k| (ph * k as f32 * TAU).sin() / k as f32).sum::<f32>() * 0.17 * (t * 14.0).min(1.0) * end } }).collect()
}

/// A firecracker: a snap, the paper tearing, and the thump that the houses give back.
fn bang(k: i32) -> Vec<f32> { let (mut low, mut body) = (0.0f32, 0.0f32); let h = |j| hash(k, 900 + j); let (snap, tail, tone) = (0.006 + 0.004 * h(1), 0.055 + 0.05 * h(2), 90.0 + 60.0 * h(3)); (0..(0.55 * RATE as f32) as usize).map(|i| { let t = i as f32 / RATE as f32; let n = hash(i as i32, 77 + k) * 2.0 - 1.0; low += (n - low) * 0.10; body += (n - body) * 0.42; let echo = [0.031f32, 0.067, 0.112].iter().enumerate().map(|(j, d)| if t > *d { (-(t - d) / 0.05).exp() * [0.20, 0.13, 0.08][j] } else { 0.0 }).sum::<f32>(); ((t * 9000.0).min(1.0) * (n * (-t / snap).exp() * 0.95 + body * (-t / tail).exp() * 0.75 + (t * tone * TAU).sin() * (-t / 0.045).exp() * 0.55) + low * echo * 2.2).clamp(-1.0, 1.0) }).collect() }
/// Sparks: half a second of hiss with crackles in it.
fn fizz(k: i32) -> Vec<f32> { let (mut was, mut pop) = (0.0f32, 0.0f32); let n = (0.62 * RATE as f32) as usize; (0..n).map(|i| { let u = i as f32 / n as f32; let r = hash(i as i32, 177 + k) * 2.0 - 1.0; let hi = r - was; was = r; if hash(i as i32, 377 + k) < 0.0012 { pop = 0.5; } pop *= 0.97; (hi * 0.14 + r * pop) * (u * 8.0).min(1.0) * ((1.0 - u) * 5.0).min(1.0) }).collect() }

// ---------- the game's side
enum Ask { Town(Arc<Town>), Look(Vec3, Quat, Vec<Mouth>) }
/// Who sends the rays out: what stands between the ear and each sound, and what the houses answer. With a speaker, each on a thread of its own; for a file, in step with the game.
struct Scout { asks: Option<[mpsc::Sender<Ask>; 2]>, rays: Option<(Rays, Arc<Mutex<Rays>>)>, /** what sounds somewhere: how loud, and how long still */ mouths: HashMap<u64, (Mouth, f32, f32)>, head: (Vec3, Quat), clear: bool, since: f32, was: Vec3 }
impl Scout {
    /// Takes what was asked last, and the last town before it.
    fn newest(rx: &mpsc::Receiver<Ask>) -> Option<(Option<Arc<Town>>, Option<(Vec3, Quat, Vec<Mouth>)>)> { let mut q = rx.recv().ok()?; let (mut town, mut look) = (None, None); loop { match q { Ask::Town(t) => town = Some(t), Ask::Look(a, b, c) => look = Some((a, b, c)) } match rx.try_recv() { Ok(n) => q = n, Err(_) => return Some((town, look)) } } }
    fn new(s: &Arc<Steam>, tx: &mpsc::Sender<Msg>, wait: bool) -> Result<(Scout, Arc<Mutex<Rays>>), String> {
        let (mut look, back) = (Rays::new(s, false)?, Arc::new(Mutex::new(Rays::new(s, true)?))); let mut q = Scout { asks: None, rays: None, mouths: HashMap::new(), head: (Vec3::ZERO, Quat::IDENTITY), clear: true, since: 9.0, was: Vec3::ZERO }; let b = back.clone(); if wait { q.rays = Some((look, b)); return Ok((q, back)); }
        let (ta, ra) = mpsc::channel(); let (tb, rb) = mpsc::channel(); let (t1, t2) = (tx.clone(), tx.clone()); std::thread::spawn(move || while let Some((t, l)) = Scout::newest(&ra) { if let Some(t) = t { if let Err(e) = look.town(&t) { eprintln!("{e}"); } } if let Some((at, q, l)) = l { if t1.send(Msg::Heard(look.look(at, q, &l))).is_err() { break; } } });
        std::thread::spawn(move || while let Some((t, l)) = Scout::newest(&rb) { let mut r = b.lock().unwrap(); if let Some(t) = t { if let Err(e) = r.town(&t) { eprintln!("{e}"); } } if let Some((at, q, _)) = l { if t2.send(Msg::Answer(r.answer(at, q))).is_err() { break; } } }); q.asks = Some([ta, tb]); Ok((q, back))
    }
    fn town(&mut self, t: Town) { let t = Arc::new(t); self.since = 9.0; if let Some(a) = &self.asks { for a in a { let _ = a.send(Ask::Town(t.clone())); } } if let Some((a, b)) = &mut self.rays { for r in [a, &mut *b.lock().unwrap()] { if let Err(e) = r.town(&t) { eprintln!("{e}"); } } } }
    fn add(&mut self, id: u64, p: &Put, left: f32) { if let Spot::At(at, wide) = p.spot { self.mouths.insert(id, (Mouth { id, at, wide: (wide * 0.5).clamp(0.3, 2.5), face: p.face }, p.gain, left)); } }
    fn tick(&mut self, dt: f32, tx: &mpsc::Sender<Msg>) {
        let (at, q) = self.head; self.since += dt; for m in self.mouths.values_mut() { m.2 -= dt; } self.mouths.retain(|_, m| m.2 > 0.0); let mut l: Vec<(Mouth, f32)> = self.mouths.values().map(|m| (m.0, m.1)).collect(); l.sort_by(|a, b| b.1.total_cmp(&a.1)); let (see, rest): (Vec<_>, Vec<_>) = l.into_iter().map(|m| m.0).partition(|m| !self.clear && m.at.distance(at) < 95.0); let over = see.len().saturating_sub(Rays::MOST); let rest: Vec<(u64, Heard)> = rest.iter().chain(&see[see.len() - over..]).map(|m| (m.id, Heard::CLEAR)).collect(); if !rest.is_empty() { let _ = tx.send(Msg::Heard(rest)); }
        // a sound on a wall is heard from just before it
        let see: Vec<Mouth> = see.into_iter().take(Rays::MOST).map(|m| { let d = at - m.at; Mouth { at: m.at + d * (0.8 / d.length().max(2.0)), ..m } }).collect(); let back = !self.clear && (self.since > 1.0 || self.since > 0.2 && self.was.distance(at) > 1.5); if back { self.since = 0.0; self.was = at; }
        if let Some([a, b]) = &self.asks { if !see.is_empty() { let _ = a.send(Ask::Look(at, q, see)); } if back { let _ = b.send(Ask::Look(at, q, Vec::new())); } } else if let Some((a, b)) = &mut self.rays { if !see.is_empty() { let _ = tx.send(Msg::Heard(a.look(at, q, &see))); } if back { let _ = tx.send(Msg::Answer(b.lock().unwrap().answer(at, q))); } }
    }
}
pub struct Sound { _out: Option<(OutputStream, OutputStreamHandle)>, tx: mpsc::Sender<Msg>, over: Arc<AtomicU64>, bank: HashMap<String, Arc<Clip>>, kinds: HashMap<String, usize>, last: HashMap<String, usize>, dir: String, tapes: HashMap<String, u32>, next: u32, n: i32, space: Space, said: [f32; 3], level_was: f32, pub level: f32, scout: Option<Scout>, phones: bool, /** a file instead of a speaker */ tape: Option<(Box<Desk>, Vec<f32>, f64)> }
impl Sound {
    fn make(dir: &str, assets: &str, level: f32, wait: bool) -> Result<(Sound, Desk), String> {
        let p = format!("{assets}/sounds.bin"); let miss = |_| format!("{p} is missing. Run: node volta-rs/bake/bake.mjs sounds"); let b = std::fs::read(&p).map_err(|_| miss(()))?; let h = u32::from_le_bytes(b.get(..4).ok_or(miss(()))?.try_into().unwrap()) as usize; let head: serde_json::Value = serde_json::from_slice(b.get(4..4 + h).ok_or(miss(()))?).map_err(|e| e.to_string())?; let data = &b[4 + h..];
        let (mut bank, mut kinds) = (HashMap::new(), HashMap::new()); for s in head["sounds"].as_array().into_iter().flatten() { let n = |k: &str| s[k].as_f64().unwrap_or(0.0); let (at, len, ch) = (n("at") as usize, n("n") as usize, n("ch") as usize); let d: Vec<i16> = data.get(at * 2..(at + len * ch) * 2).ok_or(miss(()))?.chunks_exact(2).map(|q| i16::from_le_bytes([q[0], q[1]])).collect(); let name = s["name"].as_str().unwrap_or("").to_string(); if s["loop"] == false { *kinds.entry(name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).or_insert(0) += 1; } bank.insert(name, Arc::new(Clip { rate: n("rate") as f32, ch, n: len, gain: n("gain") as f32, d })); }
        for k in 0..4 { bank.insert(format!("bang{k}"), Arc::new(Clip::of(RATE as f32, &bang(k)))); } kinds.insert("bang".into(), 4); for k in 0..3 { bank.insert(format!("fizz{k}"), Arc::new(Clip::of(RATE as f32, &fizz(k)))); } kinds.insert("fizz".into(), 3);
        for (name, v) in crate::feathers::all() { if name != "rush" { *kinds.entry(name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).or_insert(0) += 1; } bank.insert(name, Arc::new(Clip::of(crate::feathers::RATE, &v))); }
        let (tx, rx) = mpsc::channel(); let over = Arc::new(AtomicU64::new(0)); let three = if std::env::var_os("VOLTA_FLAT").is_some() { Err("left out".to_string()) } else { Steam::load(assets) }.and_then(|s| { let (q, back) = Scout::new(&s, &tx, wait)?; Ok((q, Box::new(Scape::new(&s, back)?))) }); let (scout, scape) = match three { Ok((a, b)) => (Some(a), Some(b)), Err(e) => { eprintln!("no sound from all sides, only left and right: {e}"); (None, None) } };
        let desk = Desk::new(rx, over.clone(), level, scape); Ok((Sound { _out: None, tx, over, bank, kinds, last: HashMap::new(), dir: dir.into(), tapes: HashMap::new(), next: 1, n: 0, space: Space::default(), said: [0.0; 3], level_was: level, level, scout, phones: true, tape: None }, desk))
    }
    pub fn open(dir: &str, assets: &str, level: f32) -> Result<Sound, String> { let (mut s, desk) = Sound::make(dir, assets, level, false)?; std::thread::spawn(crate::band::load); let (o, h) = OutputStream::try_default().map_err(|e| e.to_string())?; h.play_raw(desk).map_err(|e| e.to_string())?; s._out = Some((o, h)); Ok(s) }
    /// The same desk without a speaker: `tick` works out what would have been heard, and `write` keeps it.
    pub fn record(dir: &str, assets: &str) -> Result<Sound, String> { let (mut s, desk) = Sound::make(dir, assets, 0.7, true)?; crate::band::load(); s.tape = Some((Box::new(desk), Vec::new(), 0.0)); Ok(s) }
    pub fn write(&self, path: &str) -> Result<(), String> { let Some((_, v, _)) = &self.tape else { return Ok(()) }; let v = &v[..v.len() & !1]; let n = v.len() as u32 * 2; let mut b = Vec::with_capacity(n as usize + 44); b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(RATE.to_le_bytes()); b.extend((RATE * 4).to_le_bytes()); b.extend(4u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes()); for s in v { b.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } std::fs::write(path, b).map_err(|e| e.to_string())?; println!("{path}: {:.1} s of sound", v.len() as f32 / 2.0 / RATE as f32); Ok(()) }
    fn send(&self, m: Msg) { let _ = self.tx.send(m); }
    /// Whether sounds come from where they are.
    pub fn three(&self) -> bool { self.scout.is_some() }
    /// For headphones, or for speakers that stand left and right of the screen.
    pub fn phones(&mut self, on: bool) { if on != self.phones { self.phones = on; self.send(Msg::Phones(on)); } }
    /// Where the ears are and how the head is turned. clear: nothing stands in the way, as in a room, a station or a tunnel.
    pub fn head(&mut self, at: Vec3, q: Quat, clear: bool) { if let Some(h) = &mut self.scout { h.head = (at, q); h.clear = clear; let _ = self.tx.send(Msg::Head(at, q)); } }
    /// The houses round about.
    pub fn town(&mut self, t: Town) { if let Some(h) = &mut self.scout { h.town(t); } }
    /// A short sound, and its name for the rays if it has a place.
    fn put(&mut self, c: Arc<Clip>, p: Put, wait: f32, bus: Bus) { self.n += 1; let mut id = 0; if let (Some(h), Spot::At(..)) = (&mut self.scout, p.spot) { id = 1 << 63 | self.n as u64; h.add(id, &p, wait + c.n as f32 / c.rate / p.rate.max(0.1)); } self.send(Msg::Shot(id, c, p, wait, bus)); }
    /// One of several alike, never the same twice running.
    fn pick(&mut self, name: &str) -> Option<Arc<Clip>> { if let Some(c) = self.bank.get(name) { return Some(c.clone()); } let n = *self.kinds.get(name)?; self.n += 1; let mut k = (hash(self.n, 4099) * n as f32) as usize % n; if self.last.get(name) == Some(&k) { k = (k + 1) % n; } self.last.insert(name.into(), k); self.bank.get(&format!("{name}{k}")).cloned() }
    pub fn music(&mut self, v: f32) { self.send(Msg::Music(v)); }
    pub fn shot(&mut self, name: &str, p: Put, wait: f32, bus: Bus) { if p.gain < 0.0015 || self.level < 0.01 { return; } if let Some(c) = self.pick(name) { self.put(c, p, wait, bus); } else { debug_assert!(false, "no sound {name}"); } }
    /// A sound that goes on for as long as it is asked for, frame after frame. The key tells two alike apart.
    pub fn bed(&mut self, key: u64, name: &str, p: Put, tau: f32) { if let Some(c) = self.bank.get(name) { let key = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ name.bytes().fold(7, |a, b| a * 31 + b as u64) | 1) & (1 << 62) - 1; if let Some(h) = self.scout.as_mut().filter(|_| p.gain > 0.0005) { h.add(key, &p, 0.1); } self.send(Msg::Loop(key, c.clone(), p, tau)); } }
    /// Thunder from so many metres away. It is worked out while its sound is still on its way.
    pub fn thunder(&mut self, far: f32, ground: bool, n: i32, pan: f32, to: Vec3, shut: f32) { if self.level < 0.01 { return; } let (tx, start) = (self.tx.clone(), std::time::Instant::now()); let tape = self.tape.is_some(); let make = move || { let v = crate::game::storm::clap(far, ground, n, 24000.0); let late = if tape { 0.0 } else { start.elapsed().as_secs_f32() }; let _ = tx.send(Msg::Shot(0, Arc::new(Clip::of(24000.0, &v)), Put { spot: Spot::At(to, far * 1.4), ..Put::at(1.25 * shut / (1.0 + (far / 1700.0).powf(1.3))) }.pan(pan).low(if shut < 0.9 { 700.0 } else { 14000.0 }).send(0.25), (far / 340.0 - late).max(0.0), Bus::Town)); }; if tape { make(); } else { std::thread::spawn(make); } }
    pub fn space(&mut self, s: Space) { if s != self.space { self.space = s; self.send(Msg::Space(s)); } }
    pub fn muffle(&self, hz: f32) { self.send(Msg::Muffle(hz)); }
    pub fn score(&self, on: f32, heat: f32, mood: usize) { self.send(Msg::Score(on, heat, mood)); }
    /// How high the pigeon is, 0 to 1, and how steeply it goes up or down: see wing.rs.
    pub fn year(&self, season: usize) { self.send(Msg::Year(season)); }
    pub fn sky(&self, high: f32, lean: f32) { self.send(Msg::Sky(high, lean)); }
    /// A few notes for something that happened, out of the chord that sounds just then: 0 a touch, 1 found, 2 a great thing done.
    pub fn sting(&self, k: u8, v: f32) { self.send(Msg::Sting(k, v)); }
    pub fn tone(&self, kind: u8, f: f32, v: f32) { match kind { 0 | 1 => self.send(Msg::Shot(0, Arc::new(Clip::of(RATE as f32, &note(kind, f))), Put::at(v).send(0.3), 0.0, Bus::Game)), 2 => if let Some(c) = self.bank.get("cathedral") { self.send(Msg::Shot(0, c.clone(), Put::at(v).rate(f / 220.0).send(0.3), 0.0, Bus::Town)); }, _ => {} } }
    /// Somebody says a line. No more than three at once; false if this one was not heard.
    pub fn say(&mut self, who: &Throat, text: &str, p: Put) -> bool { if self.level < 0.01 || p.gain < 0.004 { return false; } let Some(k) = self.said.iter().position(|t| *t <= 0.0) else { return false }; let v = utter(text, who); self.said[k] = v.len() as f32 / 44100.0; self.put(Arc::new(Clip::of(44100.0, &v)), p, 0.0, Bus::Talk); true }
    /// A piece of music or of the radio (a file under public/data, or beside it), from `from` seconds on. Asked for frame after frame, like a bed; false once it has come to its end.
    pub fn play(&mut self, file: &str, from: f32, round: bool, ear: Ear, p: Put, tau: f32) -> bool {
        let id = match self.tapes.get(file) { Some(id) => *id, None => { if p.gain < 0.001 { return true; } let id = self.next; self.next += 1; self.over.fetch_and(!(1 << (id % 64)), Relaxed); self.tapes.insert(file.into(), id); let (tx, path) = (self.tx.clone(), format!("{}/{file}", self.dir)); let load = move || { let Ok(b) = std::fs::read(&path) else { eprintln!("no sound {path}"); return }; let Ok(mut d) = Decoder::new(Cursor::new(b)) else { eprintln!("cannot play {path}"); return }; if from > 0.5 { let _ = d.try_seek(Duration::from_secs_f32(from)); } let (ch, rate) = (d.channels(), d.sample_rate() as f32); let it: Box<dyn Iterator<Item = f32> + Send> = if round { Box::new(d.buffered().repeat_infinite().convert_samples::<f32>()) } else { Box::new(d.convert_samples::<f32>()) }; let _ = tx.send(Msg::Tape(id, Tape { it, ch, rate, k: 1.0, a: [0.0; 2], b: [0.0; 2], over: false }, ear)); }; if self.tape.is_some() { load(); } else { std::thread::spawn(load); } id } };
        if p.gain < 0.0005 { return true; } if let Some(h) = &mut self.scout { h.add(1 << 62 | id as u64, &p, 0.1); } self.send(Msg::Play(id, p, tau)); self.seen(file); !self.done(id)
    }
    fn done(&self, id: u32) -> bool { self.over.load(Relaxed) & 1 << (id % 64) != 0 }
    fn seen(&mut self, file: &str) { self.last.insert(format!("tape:{file}"), 0); }
    /// The end of a frame: whatever was not asked for this time begins to fade.
    pub fn tick(&mut self, dt: f32) {
        self.send(Msg::Sweep); if let Some(h) = &mut self.scout { h.tick(dt, &self.tx); } if self.level != self.level_was { self.level_was = self.level; self.send(Msg::Level(self.level)); } for t in &mut self.said { *t = (*t - dt).max(0.0); }
        // a tape that nobody asked for is let go of, and starts anew the next time
        let last = &mut self.last; self.tapes.retain(|f, _| last.remove(&format!("tape:{f}")).is_some());
        if let Some((desk, out, due)) = &mut self.tape { *due += dt as f64 * RATE as f64 * 2.0; while (out.len() as f64) < *due { out.push(desk.next().unwrap_or(0.0)); } }
    }
    pub fn has(&self, name: &str) -> bool { self.bank.contains_key(name) || self.kinds.contains_key(name) }
    pub fn count(&self) -> usize { self.bank.len() }
}
