// What is heard. The beds (wind, rain, tyres, motors, rails, the hum of the town) are made as they play from a few numbers the game sets each frame; music, radio and the squares' players come from the game's own files.
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::{atomic::{AtomicU32, Ordering::Relaxed}, Arc};
use std::time::Duration;

const RATE: u32 = 44100;
/// Loudness of each bed, 0 to 1; `Pitch` is the turning speed of the motor.
#[derive(Clone, Copy)] pub enum Bed { Wind, Rain, Town, Motor, Pitch, Rail, Wheel, Sea, Crowd }
const N: usize = 9;
struct Beds { to: Arc<[AtomicU32; N]>, now: [f32; N], seed: u32, low: [f32; 6], t: f32, spin: f32, clack: f32, tick: f32 }
impl Beds { fn noise(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0 } }
impl Iterator for Beds {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        for k in 0..N { let to = f32::from_bits(self.to[k].load(Relaxed)); self.now[k] += (to - self.now[k]) * 0.00025; } let v = self.now; let dt = 1.0 / RATE as f32; self.t = (self.t + dt) % 1000.0; let n = self.noise(); let l = &mut self.low; l[0] += (n - l[0]) * 0.035; l[1] += (l[0] - l[1]) * 0.03; l[2] += (n - l[2]) * 0.35; l[3] += (n - l[3]) * 0.006; l[4] += (l[3] - l[4]) * 0.01; l[5] += (n - l[5]) * 0.12;
        let gust = 0.75 + 0.25 * (self.t * 0.9).sin() * (self.t * 0.37).cos(); let mut s = l[1] * 5.0 * v[0] * gust; s += (n - l[2]) * 0.16 * v[1] + l[5] * 0.10 * v[1]; s += l[4] * 16.0 * v[2]; let wave = (0.5 + 0.5 * (self.t * 0.55).sin()).powi(3); s += l[0] * 0.9 * v[7] * (0.25 + wave);
        self.spin = (self.spin + (28.0 + 110.0 * v[4]) * dt) % 1.0; let p = self.spin; let m = (p * std::f32::consts::TAU).sin() + 0.5 * (p * 2.0 * std::f32::consts::TAU).sin() + 0.35 * (p * 4.0 * std::f32::consts::TAU).sin() + 0.2 * (p * 6.0 * std::f32::consts::TAU).sin(); s += m * 0.09 * v[3] + l[0] * 0.5 * v[3] * v[4];
        // rails: a rumble with the beat of the joints; wheel: the ticking of a hub that runs free
        self.clack = (self.clack + dt * (0.4 + 2.2 * v[5])) % 1.0; let c = self.clack; let beat = (-c * 60.0).exp() + if c > 0.14 { (-(c - 0.14) * 60.0).exp() } else { 0.0 }; s += (l[4] * 14.0 + l[0] * 1.2 * beat + l[1] * 1.6) * v[5]; self.tick = (self.tick + dt * (6.0 + 34.0 * v[6])) % 1.0; s += (n - l[2]) * (-self.tick * 90.0).exp() * 0.07 * v[6].min(1.0).sqrt() * (v[6] > 0.02) as i32 as f32; let babble = 0.6 + 0.4 * (self.t * 7.3).sin() * (self.t * 3.1).sin(); s += (l[5] - l[0]) * 0.55 * v[8] * babble; Some(s.clamp(-1.0, 1.0))
    }
}
impl Source for Beds { fn current_frame_len(&self) -> Option<usize> { None } fn channels(&self) -> u16 { 1 } fn sample_rate(&self) -> u32 { RATE } fn total_duration(&self) -> Option<Duration> { None } }

/// Short sounds, made once: each is a list of partials or a burst of noise that dies away.
fn once() -> HashMap<&'static str, Vec<f32>> {
    let make = |secs: f32, f: &dyn Fn(f32, f32) -> f32| -> Vec<f32> { let mut seed = 7u32; (0..(secs * RATE as f32) as usize).map(|i| { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; f(i as f32 / RATE as f32, seed as f32 / u32::MAX as f32 * 2.0 - 1.0) }).collect() }; let sin = |f: f32, t: f32| (t * f * std::f32::consts::TAU).sin(); let soft = |mut v: Vec<f32>, k: f32| { let mut l = 0.0; for q in &mut v { l += (*q - l) * k; *q = l; } v }; let mut m = HashMap::new();
    m.insert("step", soft(make(0.12, &|t, n| n * (-t * 55.0).exp() * 1.4), 0.12)); m.insert("bell", make(1.1, &|t, _| { let k = if t > 0.16 { t - 0.16 } else { t }; (sin(2350.0, t) + 0.6 * sin(3920.0, t) + 0.3 * sin(5480.0, t)) * (-k * 6.0).exp() * 0.3 })); m.insert("ding", make(0.9, &|t, _| (sin(988.0, t) * (-t * 5.0).exp() + if t > 0.12 { sin(1319.0, t) * (-(t - 0.12) * 5.0).exp() } else { 0.0 }) * 0.3)); m.insert("found", make(1.4, &|t, _| [523.0, 659.0, 784.0, 1047.0].iter().enumerate().map(|(i, f)| { let s = i as f32 * 0.09; if t > s { sin(*f, t) * (-(t - s) * 4.0).exp() * 0.22 } else { 0.0 } }).sum()));
    m.insert("doors", make(1.3, &|t, _| if t < 1.0 && (t * 3.3).fract() < 0.55 { (sin(1480.0, t) + 0.3 * sin(2960.0, t)) * 0.16 } else { 0.0 })); m.insert("door", soft(make(0.3, &|t, n| (n + sin(85.0, t)) * (-t * 22.0).exp()), 0.1)); m.insert("crash", soft(make(0.5, &|t, n| (n * 1.6 + sin(120.0 - t * 90.0, t)) * (-t * 10.0).exp()), 0.3)); m.insert("thud", soft(make(0.28, &|t, n| (n * 0.7 + sin(95.0 - t * 110.0, t) * 1.6) * (-t * 19.0).exp()), 0.2)); m.insert("clang", soft(make(0.55, &|t, n| (n * 0.9 * (-t * 40.0).exp() + (sin(610.0, t) + 0.6 * sin(1430.0, t) + 0.4 * sin(2210.0, t)) * 0.5 * (-t * 11.0).exp()) * 0.8), 0.5)); m.insert("click", make(0.05, &|t, _| sin(900.0, t) * (-t * 120.0).exp() * 0.5)); m.insert("flap", soft(make(0.13, &|t, n| n * (t * 24.0).sin().max(0.0) * (-t * 18.0).exp() * 2.0), 0.1)); m.insert("wings", soft(make(0.75, &|t, n| n * ((t * 11.0).fract() * 3.14).sin() * (-t * 2.6).exp() * 1.7), 0.1)); m.insert("coo", make(0.7, &|t, _| { let f = 330.0 + 60.0 * (t * 9.0).sin(); (sin(f, t) + 0.3 * sin(f * 2.0, t)) * ((t / 0.7) * 3.14).sin().max(0.0) * (0.6 + 0.4 * (t * 150.0).sin()) * 0.35 })); m.insert("horn", make(0.5, &|t, _| (sin(420.0, t) + sin(525.0, t) + 0.4 * sin(1050.0, t)) * 0.2 * (1.0 - (t * 2.0).powi(8)).max(0.0))); m
}
pub struct Sound { _out: OutputStream, h: OutputStreamHandle, to: Arc<[AtomicU32; N]>, _bed: Sink, shots: HashMap<&'static str, Vec<f32>>, dir: String, music: Option<(String, Sink, f32)>, old: Vec<(Sink, f32)>, loops: HashMap<String, Sink>, pub level: f32, talk: Option<Sink>, bed_level: f32 }
impl Sound {
    pub fn open(dir: &str, level: f32) -> Result<Sound, String> {
        let (out, h) = OutputStream::try_default().map_err(|e| e.to_string())?; let to: Arc<[AtomicU32; N]> = Arc::new(std::array::from_fn(|_| AtomicU32::new(0))); let bed = Sink::try_new(&h).map_err(|e| e.to_string())?; bed.append(Beds { to: to.clone(), now: [0.0; N], seed: 77, low: [0.0; 6], t: 0.0, spin: 0.0, clack: 0.0, tick: 0.0 }); bed.set_volume(level); Ok(Sound { _out: out, h, to, _bed: bed, shots: once(), dir: dir.into(), music: None, old: Vec::new(), loops: HashMap::new(), level, talk: None, bed_level: level })
    }
    pub fn bed(&self, b: Bed, v: f32) { self.to[b as usize].store(if v.is_finite() { v.clamp(0.0, 1.5) } else { 0.0 }.to_bits(), Relaxed); }
    pub fn play(&self, name: &str, v: f32) { if self.level < 0.01 { return; } if let Some(s) = self.shots.get(name) { let _ = self.h.play_raw(rodio::buffer::SamplesBuffer::new(1, RATE, s.clone()).amplify(v * self.level)); } }
    /// One note. kind: 0 a reed, as in a cobla; 1 a fiddle; 2 a great bell; 3 a rocket far up.
    pub fn tone(&self, kind: u8, f: f32, v: f32) {
        if self.level < 0.01 { return; } let secs = [0.55, 0.75, 3.4, 1.3][kind as usize % 4]; let sin = |f: f32, t: f32| (t * f * std::f32::consts::TAU).sin(); let mut seed = 99u32; let mut low = 0.0; let s: Vec<f32> = (0..(secs * RATE as f32) as usize).map(|i| { let t = i as f32 / RATE as f32; let end = ((secs - t) * 14.0).min(1.0); match kind { 0 => { let g = f * (1.0 + 0.004 * sin(5.5, t)); (1..9).map(|k| sin(g * k as f32, t) * [0.5, 0.7, 1.0, 0.8, 0.5, 0.35, 0.2, 0.12][k - 1]).sum::<f32>() * 0.10 * (t * 40.0).min(1.0) * end } 1 => { let ph = f * t + 0.012 * f / 5.8 * sin(5.8, t) * (t * 4.0).min(1.0); (1..8).map(|k| (ph * k as f32 * std::f32::consts::TAU).sin() / k as f32).sum::<f32>() * 0.17 * (t * 14.0).min(1.0) * end } 2 => [(0.5, 0.5, 0.9), (1.0, 1.0, 1.1), (1.19, 0.7, 1.4), (1.5, 0.4, 1.8), (2.0, 0.6, 2.2), (2.74, 0.3, 3.5)].iter().map(|(m, a, d)| sin(f * m, t) * a * (-t * d).exp()).sum::<f32>() * 0.22 * end, _ => { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; low += (seed as f32 / u32::MAX as f32 * 2.0 - 1.0 - low) * 0.06; (low * 3.0 + sin(f * (1.0 - t * 0.3), t) * 0.5) * (-t * 5.0).exp() } } }).collect(); let _ = self.h.play_raw(rodio::buffer::SamplesBuffer::new(1, RATE, s).amplify(v * self.level));
    }
    fn file(&self, f: &str) -> Option<Decoder<BufReader<File>>> { Decoder::new(BufReader::new(File::open(format!("{}/{f}", self.dir)).ok()?)).ok() }
    /// The music that should play now, or none; the last one fades out under it.
    pub fn music(&mut self, f: Option<&str>, v: f32) {
        if self.music.as_ref().map(|m| m.0.as_str()) == f { if let Some(m) = &mut self.music { m.2 = v; } return; } if let Some((_, s, v)) = self.music.take() { self.old.push((s, v)); } let Some(f) = f else { return }; if let (Some(d), Ok(s)) = (self.file(f), Sink::try_new(&self.h)) { s.set_volume(0.0); s.append(d); self.music = Some((f.into(), s, v)); }
    }
    pub fn count(&self) -> usize { self.loops.len() }
    pub fn over(&self) -> bool { self.music.as_ref().is_none_or(|m| m.1.empty()) }
    /// Something that sounds at a place: as loud as it is near.
    pub fn around(&mut self, f: &str, v: f32) { if v < 0.01 && !self.loops.contains_key(f) { return; } if !self.loops.contains_key(f) { if let (Some(d), Ok(s)) = (self.file(f), Sink::try_new(&self.h)) { s.set_volume(0.0); s.append(d.buffered().repeat_infinite()); self.loops.insert(f.into(), s); } } if let Some(s) = self.loops.get(f) { s.set_volume(v * self.level); if v < 0.01 { s.pause(); } else { s.play(); } } }
    /// A murmur as long as what is said, without words.
    pub fn murmur(&mut self, she: bool, letters: usize) { if self.level < 0.01 { return; } let base = if she { 205.0 } else { 118.0 }; let secs = (letters as f32 * 0.045).clamp(0.5, 5.0); let mut ph = 0.0f32; let mut l = 0.0; let v: Vec<f32> = (0..(secs * RATE as f32) as usize).map(|i| { let t = i as f32 / RATE as f32; let k = (t * 5.2) as i32; let r = crate::world::hash(k, letters as i32); let f = base * (0.9 + 0.35 * r); ph = (ph + f / RATE as f32).fract(); let e = ((t * 5.2).fract() * 3.14).sin() * if r < 0.12 { 0.0 } else { 1.0 }; let s = (ph * 2.0 - 1.0) * e; l += (s - l) * (0.04 + 0.1 * r); l * 0.35 }).collect(); if let Ok(s) = Sink::try_new(&self.h) { s.set_volume(self.level); s.append(rodio::buffer::SamplesBuffer::new(1, RATE, v)); self.talk = Some(s); } }
    pub fn tick(&mut self, dt: f32) { if self.bed_level != self.level { self.bed_level = self.level; self._bed.set_volume(self.level); } if let Some((_, s, v)) = &self.music { let to = v * self.level; let n = s.volume(); s.set_volume(n + (to - n) * (1.0 - (-dt * 1.5).exp())); } for (s, _) in &self.old { s.set_volume((s.volume() - dt * 0.5).max(0.0)); } self.old.retain(|q| q.0.volume() > 0.002 && !q.0.empty()); }
}
