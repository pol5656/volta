// The players who were recorded: clarinet, flute, oboe, horn, violas and cellos of the VSCO 2 Community Edition (CC0). score.rs tells them what to play.
// A recording alone still sounds like a machine if every note begins alike. So a note that follows another is slurred: it starts past the tongue and slides over from the last one. Long notes swell and fade, their vibrato comes late, and quiet notes are duller than loud ones.
use crate::sound::RATE;
use rodio::{Decoder, Source};
use std::sync::OnceLock;

const TAU: f32 = std::f32::consts::TAU;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Who { Clarinet, Flute, Oboe, Horn, Viola, Cello }
/// One recorded note: which it is, the numbers, where its tone has come, and what brings it to the loudness of the others.
struct Take { m: f32, rate: f32, d: Vec<i16>, on: f32, gain: f32 }
/// The seconds between which every recording may go round for ever.
const ROUND: [f32; 2] = [1.26, 2.86];
macro_rules! takes { ($($dir:literal: $($m:literal $name:literal),+;)+) => { [$(&[$(($m as f32, include_bytes!(concat!("../data/band/", $dir, "/", $name, ".ogg")) as &[u8])),+] as &[(f32, &[u8])]),+] } }
const FILES: [&[(f32, &[u8])]; 6] = takes! {
    "clarinet": 53 "F3", 58 "As3", 62 "D4", 65 "F4", 70 "As4", 74 "D5", 77 "F5", 82 "As5", 86 "D6";
    "flute": 60 "C4", 64 "E4", 69 "A4", 72 "C5", 76 "E5", 81 "A5", 84 "C6", 88 "E6", 93 "A6";
    "oboe": 62 "D4", 65 "F4", 70 "As4", 74 "D5", 77 "F5", 82 "As5", 86 "D6";
    "horn": 50 "D3", 53 "F3", 57 "A3", 60 "C4", 74 "D5";
    "violas": 48 "C3", 52 "E3", 55 "G3", 59 "B3", 62 "D4", 65 "F4", 69 "A4";
    "celli": 36 "C2", 40 "E2", 43 "G2", 47 "B2", 50 "D3", 53 "F3";
};
static TAKES: OnceLock<Vec<Vec<Take>>> = OnceLock::new();
/// Unpacks the recordings: once, and away from the speaker's thread.
pub fn load() {
    TAKES.get_or_init(|| FILES.iter().map(|l| l.iter().filter_map(|(m, b)| {
        let s = Decoder::new_vorbis(std::io::Cursor::new(*b)).ok()?; let rate = s.sample_rate() as f32; let d: Vec<i16> = s.collect(); let at = |t: f32| ((t * rate) as usize).min(d.len()); if d.len() < at(ROUND[1]) + 4 { return None; }
        let loud = |a: usize, b: usize| (d[a..b].iter().map(|v| (*v as f32 / 32768.0).powi(2)).sum::<f32>() / (b - a).max(1) as f32).sqrt(); let full = loud(at(ROUND[0]), at(ROUND[1])); let w = at(0.01); let on = (0..40).find(|k| loud(k * w, (k + 1) * w) > full * 0.45).unwrap_or(0) as f32 * 0.01;
        Some(Take { m: *m, rate, on, gain: 0.55 / full.max(0.01) / 32768.0, d })
    }).collect()).collect());
}

/// A note somebody blows or bows.
pub struct Breath { who: Who, take: usize, at: f64, m: f32, /** where a slur comes from */ from: Option<f32>, t: f32, long: f32, g: f32, pan: f32, /** notes in the same lane belong to one player, who has one breath; 0 for a section */ lane: u8, pub sky: bool, luck: f32, z: [f32; 2], amp: f32 }
impl Breath {
    /// `luck` is any number from 0 to 1: no two notes are quite the same.
    pub fn new(who: Who, m: f32, g: f32, pan: f32, long: f32, wait: f32, lane: u8, sky: bool, luck: f32) -> Option<Breath> {
        let l = &TAKES.get()?[who as usize]; let take = (0..l.len()).min_by(|a, b| (l[*a].m - m).abs().total_cmp(&(l[*b].m - m).abs()))?; Some(Breath { who, take, at: ((l[take].on - 0.045).max(0.0) * l[take].rate) as f64, m, from: None, t: -wait, long, g, pan, lane, sky, luck, z: [0.0; 2], amp: 0.0 })
    }
    pub fn over(&self) -> bool { self.t > self.long + self.fall() * 1.4 }
    /// Seconds until it begins, and until it ends.
    fn span(&self) -> [f32; 2] { [-self.t, self.long - self.t] }
    /// If this player is still blowing when the next note comes, the two hang together.
    pub fn slur(&mut self, next: &mut Breath) { if self.lane == 0 || self.lane != next.lane || self.sky != next.sky { return; } let ([a, b], [c, _]) = (self.span(), next.span()); if a < c && b > c - 0.09 { next.from = Some(self.m); if let Some(q) = TAKES.get().map(|l| &l[next.who as usize][next.take]) { next.at = ((q.on + 0.12) * q.rate) as f64; } self.long = c + self.t + 0.035; } }
    fn fall(&self) -> f32 { match self.who { Who::Viola | Who::Cello => 0.45, Who::Horn => 0.22, Who::Clarinet => 0.13, _ => 0.11 } }
    pub fn block(&mut self, on: f32, music: &mut [[f32; 2]], send: &mut [f32]) {
        let n = music.len(); let dt = n as f32 / RATE as f32; if self.t < 0.0 { self.t += dt; return; } let Some(q) = TAKES.get().map(|l| &l[self.who as usize][self.take]) else { self.t += dt; return }; let t = self.t; let bowed = matches!(self.who, Who::Viola | Who::Cello);
        // pitch: the slide out of the last note, or the lip that finds the note; then the vibrato, once the note stands
        let slide = match self.from { Some(f) => { let u = (t / if self.who == Who::Clarinet { 0.060 } else { 0.042 }).min(1.0); (f - self.m).clamp(-5.0, 5.0) * (1.0 - u * u * (3.0 - 2.0 * u)) } None => match self.who { Who::Clarinet => -(0.10 + 0.45 * self.luck * self.luck) * (-t / 0.040).exp(), Who::Horn => -0.18 * (-t / 0.05).exp(), Who::Flute => 0.10 * (-t / 0.03).exp(), _ => 0.0 } };
        let (after, deep, fast) = match self.who { Who::Clarinet => (0.50, 0.11, 4.6), Who::Flute => (0.30, 0.13, 5.0), Who::Oboe => (0.35, 0.10, 5.3), _ => (9.0, 0.0, 5.0) }; let wave = (TAU * (fast + 0.5 * self.luck) * t + 0.5 * (t * 1.7 + self.luck * 6.0).sin()).sin() * ((t - after) / 0.45).clamp(0.0, 1.0); let stray = 0.030 * (t * 2.3 + self.luck * 40.0).sin();
        let step = (2f32.powf((self.m - q.m + slide + wave * deep + stray) / 12.0) * q.rate / RATE as f32) as f64;
        // breath: longer notes grow and then give way
        let rise = if bowed { (t / 0.40).min(1.0) } else if self.from.is_some() { (t / 0.040).min(1.0) } else { (t / 0.012).min(1.0) }; let gone = ((self.long + self.fall() - t) / self.fall()).clamp(0.0, 1.0); let arc = if self.long > 0.7 { let u = (t / self.long).clamp(0.0, 1.0); 0.72 + 0.34 * (std::f32::consts::PI * u.powf(0.75)).sin() } else { 0.92 }; let amp = rise * gone * gone.sqrt() * arc * (1.0 + 0.10 * wave);
        let bright = match self.who { /* rounder the higher it goes, or the recordings differ too much */ Who::Clarinet => (4300.0 - (self.m - 65.0).max(0.0) * 170.0).max(2000.0), Who::Flute => 8500.0, Who::Oboe => 5200.0, Who::Horn => 3000.0, Who::Viola => 3400.0, Who::Cello => 2400.0 }; let a = 1.0 - (-TAU * bright * (0.35 + 0.65 * amp.min(1.0)) / RATE as f32).exp();
        let (l, r, wet) = ((1.0 - self.pan).sqrt() * self.g * on, (1.0 + self.pan).sqrt() * self.g * on, self.g * on * if self.sky { 0.50 } else { 0.34 }); let was = self.amp; self.amp = amp; let (lo, hi) = ((ROUND[0] * q.rate) as f64, (ROUND[1] * q.rate) as f64);
        for i in 0..n {
            let (k, x) = (self.at as usize, self.at.fract() as f32); let p = |j: usize| q.d[(k + j).min(q.d.len() - 1)] as f32; let (p0, p1, p2, p3) = (if k > 0 { q.d[k - 1] as f32 } else { p(0) }, p(0), p(1), p(2)); let v = p1 + 0.5 * x * (p2 - p0 + x * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + x * (3.0 * (p1 - p2) + p3 - p0))); self.at += step; if self.at >= hi { self.at -= hi - lo; }
            self.z[0] += (v * q.gain - self.z[0]) * a; self.z[1] += (self.z[0] - self.z[1]) * a; let v = self.z[1] * (was + (amp - was) * i as f32 / n as f32); music[i][0] += v * l; music[i][1] += v * r; send[i] += v * wet;
        }
        self.t += dt;
    }
}
