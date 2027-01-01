// The mixing desk. Everything heard goes through here in stereo: short sounds, loops that have a place in the street, voices, tapes (music and radio) and the score that writes itself (score.rs).
// The game says each frame what sounds and where (ears.rs); a loop or a tape it no longer mentions fades away. The desk runs on the speaker's own thread, or, for the checks, writes a file.
use crate::score::Score;
use crate::world::hash;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Source};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, mpsc, Arc};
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

/// How a sound is played: loudness, speed, the highest note let through (hertz), left -1 to right 1, and how much of it the walls get.
#[derive(Clone, Copy)] pub struct Put { pub gain: f32, pub rate: f32, pub low: f32, pub pan: f32, pub send: f32 }
impl Put { pub fn at(gain: f32) -> Put { Put { gain, rate: 1.0, low: 20000.0, pan: 0.0, send: 0.1 } } pub fn loud(self, gain: f32) -> Put { Put { gain, ..self } } pub fn rate(self, rate: f32) -> Put { Put { rate, ..self } } pub fn low(self, low: f32) -> Put { Put { low, ..self } } pub fn pan(self, pan: f32) -> Put { Put { pan, ..self } } pub fn send(self, send: f32) -> Put { Put { send, ..self } } }
/// Which part of the desk: the town (with its echo), voices (the music makes way for them), and what belongs to the game and not to the street.
#[derive(Clone, Copy, PartialEq)] pub enum Bus { Town, Talk, Game }
/// The room the ears are in: seconds a sound takes to die, how loud the echo is, how dull; and the walls left and right: seconds there and back, loudness.
#[derive(Clone, Copy, PartialEq)] pub struct Space { pub t60: f32, pub wet: f32, pub damp: f32, pub slap: [[f32; 2]; 2] }
impl Default for Space { fn default() -> Space { Space { t60: 0.8, wet: 0.2, damp: 4500.0, slap: [[0.05, 0.0]; 2] } } }
/// How a tape is heard: as it is, out of the speakers of a car, or from a stage across the square.
#[derive(Clone, Copy, PartialEq)] pub enum Ear { Plain, Car, Stage }

enum Msg { Shot(Arc<Clip>, Put, f32, Bus), Loop(u64, Arc<Clip>, Put, f32), Space(Space), Tape(u32, Tape, Ear), Play(u32, Put, f32), Score(f32, f32, usize), Sky(f32, f32), Year(usize), Sting(u8, f32), Level(f32), Muffle(f32), Sweep }

struct Tape { it: Box<dyn Iterator<Item = f32> + Send>, ch: u16, rate: f32, k: f32, a: [f32; 2], b: [f32; 2], over: bool }
impl Tape {
    fn next(&mut self) -> [f32; 2] {
        self.k += self.rate / RATE as f32; while self.k >= 1.0 { self.k -= 1.0; self.a = self.b; let l = self.it.next(); self.over |= l.is_none(); let l = l.unwrap_or(0.0); let mut r = l; for c in 1..self.ch { let q = self.it.next().unwrap_or(0.0); if c == 1 { r = q; } } self.b = [l, r]; }
        [0, 1].map(|c| self.a[c] + (self.b[c] - self.a[c]) * self.k)
    }
}
struct Deck { id: u32, tape: Tape, ear: Ear, now: Ramp, to: Put, tau: f32, fresh: bool, age: f32, z: [[f32; 6]; 2] }
/// What a voice glides through: loudness of each ear and of the echo, speed, dullness.
#[derive(Clone, Copy, Default)] struct Ramp { l: f32, r: f32, s: f32, rate: f32, a: f32 }
impl Ramp {
    fn of(p: &Put) -> Ramp { let pan = p.pan.clamp(-0.95, 0.95); Ramp { l: p.gain * (1.0 - pan).sqrt(), r: p.gain * (1.0 + pan).sqrt(), s: p.gain * p.send, rate: p.rate, a: pole(p.low) } }
    fn near(self, to: Ramp, k: f32) -> Ramp { let m = |a: f32, b: f32| a + (b - a) * k; Ramp { l: m(self.l, to.l), r: m(self.r, to.r), s: m(self.s, to.s), rate: m(self.rate, to.rate), a: m(self.a, to.a) } }
}
fn pole(hz: f32) -> f32 { if hz >= 19000.0 { 1.0 } else { 1.0 - (-TAU * hz.max(20.0) / RATE as f32).exp() } }

struct Voice { key: u64, clip: Arc<Clip>, pos: f64, now: Ramp, to: Ramp, tau: f32, wait: f32, bus: Bus, fresh: bool, z: [f32; 4] }
/// Eight delays that feed each other: the tail of a room. And one long memory of what was sent, read twice, for the walls on either side.
struct Echo { line: [Vec<f32>; 8], at: usize, dull: [f32; 8], hp: [f32; 2], mem: Vec<f32>, m: usize, now: Space, to: Space, sz: [f32; 2] }
const LINES: [usize; 8] = [1433, 1601, 1867, 2053, 2251, 2399, 2617, 2797];
impl Echo {
    fn new() -> Echo { Echo { line: LINES.map(|n| vec![0.0; n]), at: 0, dull: [0.0; 8], hp: [0.0; 2], mem: vec![0.0; 24000], m: 0, now: Space::default(), to: Space::default(), sz: [0.0; 2] } }
    fn block(&mut self, send: &[f32; B], out: &mut [[f32; 2]; B]) {
        let k = 0.012; let (n, t) = (&mut self.now, &self.to); n.t60 += (t.t60 - n.t60) * k; n.wet += (t.wet - n.wet) * k; n.damp += (t.damp - n.damp) * k; for i in 0..2 { for j in 0..2 { n.slap[i][j] += (t.slap[i][j] - n.slap[i][j]) * k; } }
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
struct Desk { rx: mpsc::Receiver<Msg>, over: Arc<AtomicU64>, voices: Vec<Voice>, decks: Vec<Deck>, echo: Echo, /** the room the players of band.rs sit in, wherever the ears are */ hall: Echo, score: Score, level: [f32; 2], muffle: [f32; 2], mz: [f32; 2], talk: f32, limit: f32, out: [[f32; 2]; B], at: usize }
impl Desk {
    fn new(rx: mpsc::Receiver<Msg>, over: Arc<AtomicU64>, level: f32) -> Desk { Desk { rx, over, voices: Vec::with_capacity(96), decks: Vec::new(), echo: Echo::new(), hall: { let s = Space { t60: 2.3, wet: 0.34, damp: 4600.0, slap: [[0.03, 0.0]; 2] }; Echo { now: s, to: s, ..Echo::new() } }, score: Score::new(), level: [level; 2], muffle: [20000.0; 2], mz: [0.0; 2], talk: 0.0, limit: 0.0, out: [[0.0; 2]; B], at: 2 * B } }
    fn read(&mut self) {
        while let Ok(m) = self.rx.try_recv() { match m {
            Msg::Shot(clip, p, wait, bus) => if self.voices.iter().filter(|v| v.key == 0 && v.wait <= 0.0).count() < 56 || wait > 0.0 || bus != Bus::Town { let r = Ramp::of(&p); self.voices.push(Voice { key: 0, clip, pos: 0.0, now: r, to: r, tau: 0.1, wait: wait * RATE as f32, bus, fresh: true, z: [0.0; 4] }); }
            Msg::Loop(key, clip, p, tau) => { let to = Ramp::of(&p); if let Some(v) = self.voices.iter_mut().find(|v| v.key == key && Arc::ptr_eq(&v.clip, &clip)) { v.to = to; v.tau = tau; v.fresh = true; } else if p.gain > 0.0005 { let pos = hash((key & 0xffff) as i32, self.voices.len() as i32) as f64 * (clip.n - 1) as f64; self.voices.push(Voice { key, clip, pos, now: Ramp { l: 0.0, r: 0.0, s: 0.0, ..to }, to, tau, wait: 0.0, bus: Bus::Town, fresh: true, z: [0.0; 4] }); } }
            Msg::Space(s) => self.echo.to = s, Msg::Level(v) => self.level[1] = v, Msg::Muffle(v) => self.muffle[1] = v,
            Msg::Tape(id, tape, ear) => self.decks.push(Deck { id, tape, ear, now: Ramp::default(), to: Put::at(0.0), tau: 0.5, fresh: true, age: 0.0, z: [[0.0; 6]; 2] }),
            Msg::Play(id, p, tau) => if let Some(d) = self.decks.iter_mut().find(|d| d.id == id) { d.to = p; d.tau = tau; d.fresh = true; }
            Msg::Score(on, heat, mood) => self.score.ask(on, heat, mood), Msg::Sky(high, lean) => self.score.sky(high, lean), Msg::Year(k) => self.score.year(k), Msg::Sting(k, v) => self.score.sting(k, v),
            Msg::Sweep => { for v in self.voices.iter_mut().filter(|v| v.key != 0) { if !v.fresh { v.to = Ramp { l: 0.0, r: 0.0, s: 0.0, ..v.to }; v.tau = v.tau.min(0.3); } v.fresh = false; } for d in &mut self.decks { if !d.fresh { d.to.gain = 0.0; } d.fresh = false; } }
        } }
    }
    fn block(&mut self) {
        self.read(); let dt = B as f32 / RATE as f32; let mut town = [[0.0f32; 2]; B]; let mut game = [[0.0f32; 2]; B]; let mut talk = [[0.0f32; 2]; B]; let mut music = [[0.0f32; 2]; B]; let mut send = [0.0f32; B];
        for v in &mut self.voices {
            if v.wait >= B as f32 { v.wait -= B as f32; continue; } let from = v.wait.max(0.0) as usize; v.wait = 0.0; let was = v.now; v.now = was.near(v.to, 1.0 - (-dt / v.tau.max(0.005)).exp()); let (n, step) = (v.now, 1.0 / B as f32); let run = v.clip.rate as f64 / RATE as f64 * v.now.rate.max(0.01) as f64; let looped = v.key != 0; let two = v.clip.ch > 1; let len = v.clip.n as f64; let out = match v.bus { Bus::Town => &mut town, Bus::Talk => &mut talk, Bus::Game => &mut game };
            for i in from..B { if v.pos >= len { if looped { v.pos %= len; } else { break; } } let (j, k) = (v.pos as usize, v.pos.fract() as f32); v.pos += run; let u = i as f32 * step; let mut x = [v.clip.at(0, j, k, looped), 0.0]; x[1] = if two { v.clip.at(1, j, k, looped) } else { x[0] };
                if n.a < 0.999 { for c in 0..if two { 2 } else { 1 } { v.z[c] += (x[c] - v.z[c]) * n.a; v.z[c + 2] += (v.z[c] - v.z[c + 2]) * n.a; x[c] = v.z[c + 2]; } if !two { x[1] = x[0]; } }
                out[i][0] += x[0] * (was.l + (n.l - was.l) * u); out[i][1] += x[1] * (was.r + (n.r - was.r) * u); send[i] += (x[0] + x[1]) * 0.5 * (was.s + (n.s - was.s) * u); }
        }
        self.voices.retain(|v| if v.key == 0 { v.pos < v.clip.n as f64 } else { v.fresh || v.to.l + v.to.r > 0.0 || v.now.l + v.now.r > 0.0003 });
        for d in &mut self.decks {
            d.age += dt; let was = d.now; d.now = was.near(Ramp::of(&d.to), 1.0 - (-dt / d.tau.max(0.01)).exp()); if d.now.l + d.now.r < 0.0002 && d.to.gain < 0.0001 && !d.fresh { continue; } let a = pole(d.to.low); let (h1, l1) = match d.ear { Ear::Car => (pole(120.0), pole(6800.0)), Ear::Stage => (pole(60.0), pole(9000.0)), Ear::Plain => (0.0, 1.0) };
            for i in 0..B { let mut x = d.tape.next(); let u = i as f32 / B as f32; if d.ear != Ear::Plain { let mid = (x[0] + x[1]) * 0.5; let w = if d.ear == Ear::Car { 0.55 } else { 0.25 }; for c in 0..2 { let z = &mut d.z[c]; let mut q = mid + (x[c] - mid) * w; z[0] += (q - z[0]) * h1; q -= z[0]; z[1] += (q - z[1]) * l1; q = z[1]; x[c] = if d.ear == Ear::Car { (q * 1.7).tanh() * 0.72 } else { q }; } }
                for c in 0..2 { let z = &mut d.z[c]; z[2] += (x[c] - z[2]) * a; z[3] += (z[2] - z[3]) * a; x[c] = if a > 0.999 { x[c] } else { z[3] }; }
                music[i][0] += x[0] * (was.l + (d.now.l - was.l) * u); music[i][1] += x[1] * (was.r + (d.now.r - was.r) * u); send[i] += (x[0] + x[1]) * 0.5 * d.now.s; }
            if d.tape.over { self.over.fetch_or(1 << (d.id % 64), Relaxed); }
        }
        self.decks.retain(|d| !d.tape.over && (d.fresh || d.age < 1.0 || d.to.gain > 0.0 || d.now.l + d.now.r > 0.0002));
        let mut hall = [0.0f32; B]; self.score.block(&mut music, &mut send, &mut hall, &mut game); self.hall.block(&hall, &mut music); self.echo.block(&send, &mut town);
        self.level[0] += (self.level[1] - self.level[0]) * 0.02; self.muffle[0] += (self.muffle[1] - self.muffle[0]) * 0.02; let ma = pole(self.muffle[0]);
        for i in 0..B {
            // music steps back while somebody speaks
            let s = talk[i][0].abs().max(talk[i][1].abs()); self.talk += (s - self.talk) * if s > self.talk { 0.004 } else { 0.00004 }; let duck = 1.0 - 0.55 * (self.talk * 9.0).min(1.0); let mut o = [0.0; 2];
            for c in 0..2 { self.mz[c] += (town[i][c] - self.mz[c]) * ma; o[c] = (if ma > 0.999 { town[i][c] } else { self.mz[c] }) + talk[i][c] + game[i][c] + music[i][c] * duck; }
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
pub struct Sound { _out: Option<(OutputStream, OutputStreamHandle)>, tx: mpsc::Sender<Msg>, over: Arc<AtomicU64>, bank: HashMap<String, Arc<Clip>>, kinds: HashMap<String, usize>, last: HashMap<String, usize>, dir: String, tapes: HashMap<String, u32>, next: u32, n: i32, space: Space, said: [f32; 3], level_was: f32, pub level: f32, /** a file instead of a speaker */ tape: Option<(Box<Desk>, Vec<f32>, f64)> }
impl Sound {
    fn make(dir: &str, assets: &str, level: f32) -> Result<(Sound, Desk), String> {
        let p = format!("{assets}/sounds.bin"); let miss = |_| format!("{p} is missing. Run: node volta-rs/bake/bake.mjs sounds"); let b = std::fs::read(&p).map_err(|_| miss(()))?; let h = u32::from_le_bytes(b.get(..4).ok_or(miss(()))?.try_into().unwrap()) as usize; let head: serde_json::Value = serde_json::from_slice(b.get(4..4 + h).ok_or(miss(()))?).map_err(|e| e.to_string())?; let data = &b[4 + h..];
        let (mut bank, mut kinds) = (HashMap::new(), HashMap::new()); for s in head["sounds"].as_array().into_iter().flatten() { let n = |k: &str| s[k].as_f64().unwrap_or(0.0); let (at, len, ch) = (n("at") as usize, n("n") as usize, n("ch") as usize); let d: Vec<i16> = data.get(at * 2..(at + len * ch) * 2).ok_or(miss(()))?.chunks_exact(2).map(|q| i16::from_le_bytes([q[0], q[1]])).collect(); let name = s["name"].as_str().unwrap_or("").to_string(); if s["loop"] == false { *kinds.entry(name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).or_insert(0) += 1; } bank.insert(name, Arc::new(Clip { rate: n("rate") as f32, ch, n: len, gain: n("gain") as f32, d })); }
        for k in 0..4 { bank.insert(format!("bang{k}"), Arc::new(Clip::of(RATE as f32, &bang(k)))); } kinds.insert("bang".into(), 4); for k in 0..3 { bank.insert(format!("fizz{k}"), Arc::new(Clip::of(RATE as f32, &fizz(k)))); } kinds.insert("fizz".into(), 3);
        for (name, v) in crate::feathers::all() { if name != "rush" { *kinds.entry(name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).or_insert(0) += 1; } bank.insert(name, Arc::new(Clip::of(crate::feathers::RATE, &v))); }
        let (tx, rx) = mpsc::channel(); let over = Arc::new(AtomicU64::new(0)); let desk = Desk::new(rx, over.clone(), level); Ok((Sound { _out: None, tx, over, bank, kinds, last: HashMap::new(), dir: dir.into(), tapes: HashMap::new(), next: 1, n: 0, space: Space::default(), said: [0.0; 3], level_was: level, level, tape: None }, desk))
    }
    pub fn open(dir: &str, assets: &str, level: f32) -> Result<Sound, String> { let (mut s, desk) = Sound::make(dir, assets, level)?; std::thread::spawn(crate::band::load); let (o, h) = OutputStream::try_default().map_err(|e| e.to_string())?; h.play_raw(desk).map_err(|e| e.to_string())?; s._out = Some((o, h)); Ok(s) }
    /// The same desk without a speaker: `tick` works out what would have been heard, and `write` keeps it.
    pub fn record(dir: &str, assets: &str) -> Result<Sound, String> { let (mut s, desk) = Sound::make(dir, assets, 0.7)?; crate::band::load(); s.tape = Some((Box::new(desk), Vec::new(), 0.0)); Ok(s) }
    pub fn write(&self, path: &str) -> Result<(), String> { let Some((_, v, _)) = &self.tape else { return Ok(()) }; let v = &v[..v.len() & !1]; let n = v.len() as u32 * 2; let mut b = Vec::with_capacity(n as usize + 44); b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(RATE.to_le_bytes()); b.extend((RATE * 4).to_le_bytes()); b.extend(4u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes()); for s in v { b.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } std::fs::write(path, b).map_err(|e| e.to_string())?; println!("{path}: {:.1} s of sound", v.len() as f32 / 2.0 / RATE as f32); Ok(()) }
    fn send(&self, m: Msg) { let _ = self.tx.send(m); }
    /// One of several alike, never the same twice running.
    fn pick(&mut self, name: &str) -> Option<Arc<Clip>> { if let Some(c) = self.bank.get(name) { return Some(c.clone()); } let n = *self.kinds.get(name)?; self.n += 1; let mut k = (hash(self.n, 4099) * n as f32) as usize % n; if self.last.get(name) == Some(&k) { k = (k + 1) % n; } self.last.insert(name.into(), k); self.bank.get(&format!("{name}{k}")).cloned() }
    pub fn shot(&mut self, name: &str, p: Put, wait: f32, bus: Bus) { if p.gain < 0.0015 || self.level < 0.01 { return; } if let Some(c) = self.pick(name) { self.send(Msg::Shot(c, p, wait, bus)); } else { debug_assert!(false, "no sound {name}"); } }
    /// A sound that goes on for as long as it is asked for, frame after frame. The key tells two alike apart.
    pub fn bed(&self, key: u64, name: &str, p: Put, tau: f32) { if let Some(c) = self.bank.get(name) { self.send(Msg::Loop(key.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ name.bytes().fold(7, |a, b| a * 31 + b as u64) | 1, c.clone(), p, tau)); } }
    /// Thunder from so many metres away. It is worked out while its sound is still on its way.
    pub fn thunder(&mut self, far: f32, ground: bool, n: i32, pan: f32, shut: f32) { if self.level < 0.01 { return; } let (tx, start) = (self.tx.clone(), std::time::Instant::now()); let tape = self.tape.is_some(); let make = move || { let v = crate::game::storm::clap(far, ground, n, 24000.0); let late = if tape { 0.0 } else { start.elapsed().as_secs_f32() }; let _ = tx.send(Msg::Shot(Arc::new(Clip::of(24000.0, &v)), Put::at(1.25 * shut / (1.0 + (far / 1700.0).powf(1.3))).pan(pan).low(if shut < 0.9 { 700.0 } else { 14000.0 }).send(0.25), (far / 340.0 - late).max(0.0), Bus::Town)); }; if tape { make(); } else { std::thread::spawn(make); } }
    pub fn space(&mut self, s: Space) { if s != self.space { self.space = s; self.send(Msg::Space(s)); } }
    pub fn muffle(&self, hz: f32) { self.send(Msg::Muffle(hz)); }
    pub fn score(&self, on: f32, heat: f32, mood: usize) { self.send(Msg::Score(on, heat, mood)); }
    /// How high the pigeon is, 0 to 1, and how steeply it goes up or down: see wing.rs.
    pub fn year(&self, season: usize) { self.send(Msg::Year(season)); }
    pub fn sky(&self, high: f32, lean: f32) { self.send(Msg::Sky(high, lean)); }
    /// A few notes for something that happened, out of the chord that sounds just then: 0 a touch, 1 found, 2 a great thing done.
    pub fn sting(&self, k: u8, v: f32) { self.send(Msg::Sting(k, v)); }
    pub fn tone(&self, kind: u8, f: f32, v: f32) { match kind { 0 | 1 => self.send(Msg::Shot(Arc::new(Clip::of(RATE as f32, &note(kind, f))), Put::at(v).send(0.3), 0.0, Bus::Game)), 2 => if let Some(c) = self.bank.get("cathedral") { self.send(Msg::Shot(c.clone(), Put::at(v).rate(f / 220.0).send(0.3), 0.0, Bus::Town)); }, _ => {} } }
    /// Somebody says a line. No more than three at once; false if this one was not heard.
    pub fn say(&mut self, who: &Throat, text: &str, p: Put) -> bool { if self.level < 0.01 || p.gain < 0.004 { return false; } let Some(k) = self.said.iter().position(|t| *t <= 0.0) else { return false }; let v = utter(text, who); self.said[k] = v.len() as f32 / 44100.0; self.send(Msg::Shot(Arc::new(Clip::of(44100.0, &v)), p, 0.0, Bus::Talk)); true }
    /// A piece of music or of the radio (a file under public/data, or beside it), from `from` seconds on. Asked for frame after frame, like a bed; false once it has come to its end.
    pub fn play(&mut self, file: &str, from: f32, round: bool, ear: Ear, p: Put, tau: f32) -> bool {
        let id = match self.tapes.get(file) { Some(id) => *id, None => { if p.gain < 0.001 { return true; } let id = self.next; self.next += 1; self.over.fetch_and(!(1 << (id % 64)), Relaxed); self.tapes.insert(file.into(), id); let (tx, path) = (self.tx.clone(), format!("{}/{file}", self.dir)); let load = move || { let Ok(b) = std::fs::read(&path) else { eprintln!("no sound {path}"); return }; let Ok(mut d) = Decoder::new(Cursor::new(b)) else { eprintln!("cannot play {path}"); return }; if from > 0.5 { let _ = d.try_seek(Duration::from_secs_f32(from)); } let (ch, rate) = (d.channels(), d.sample_rate() as f32); let it: Box<dyn Iterator<Item = f32> + Send> = if round { Box::new(d.buffered().repeat_infinite().convert_samples::<f32>()) } else { Box::new(d.convert_samples::<f32>()) }; let _ = tx.send(Msg::Tape(id, Tape { it, ch, rate, k: 1.0, a: [0.0; 2], b: [0.0; 2], over: false }, ear)); }; if self.tape.is_some() { load(); } else { std::thread::spawn(load); } id } };
        if p.gain < 0.0005 { return true; } self.send(Msg::Play(id, p, tau)); self.seen(file); !self.done(id)
    }
    fn done(&self, id: u32) -> bool { self.over.load(Relaxed) & 1 << (id % 64) != 0 }
    fn seen(&mut self, file: &str) { self.last.insert(format!("tape:{file}"), 0); }
    /// The end of a frame: whatever was not asked for this time begins to fade.
    pub fn tick(&mut self, dt: f32) {
        self.send(Msg::Sweep); if self.level != self.level_was { self.level_was = self.level; self.send(Msg::Level(self.level)); } for t in &mut self.said { *t = (*t - dt).max(0.0); }
        // a tape that nobody asked for is let go of, and starts anew the next time
        let last = &mut self.last; self.tapes.retain(|f, _| last.remove(&format!("tape:{f}")).is_some());
        if let Some((desk, out, due)) = &mut self.tape { *due += dt as f64 * RATE as f64 * 2.0; while (out.len() as f64) < *due { out.push(desk.next().unwrap_or(0.0)); } }
    }
    pub fn has(&self, name: &str) -> bool { self.bank.contains_key(name) || self.kinds.contains_key(name) }
    pub fn count(&self) -> usize { self.bank.len() }
}
