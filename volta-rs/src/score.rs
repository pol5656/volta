// The music that nobody wrote down: a small band (nylon guitar, bass, cajón and palms, vibraphone, a soft organ behind) that plays by itself and follows the game.
// `heat` says how much goes on, 0 to 1: standing still only the organ breathes, on foot the guitar picks, at speed the whole band drives. The mood is the hour and the place; it changes with the bar, never within it.
// What happens in the game rings in the chord of the moment, so that finding something belongs to the tune.
use crate::sound::RATE;

const TAU: f32 = std::f32::consts::TAU;
/// Beats a minute, how late the second of two sixteenths comes, and four chords: the bass and four notes above it.
struct Mood { bpm: f32, swing: f32, chords: [[u8; 5]; 4], /** where the tune goes when it has been round twice */ away: [[u8; 5]; 4] }
pub const MORNING: usize = 0; pub const DAY: usize = 1; pub const GOLDEN: usize = 2; pub const NIGHT: usize = 3; pub const BELOW: usize = 4; pub const RAIN: usize = 5;
const MOODS: [Mood; 6] = [
    Mood { bpm: 92.0, swing: 0.06, chords: [[38, 57, 62, 66, 69], [35, 59, 62, 66, 69], [43, 59, 62, 66, 71], [45, 57, 61, 64, 69]], away: [[43, 59, 62, 66, 71], [42, 57, 61, 64, 69], [40, 59, 62, 67, 71], [45, 57, 62, 64, 69]] }, // D: the town wakes
    Mood { bpm: 106.0, swing: 0.10, chords: [[43, 59, 62, 67, 71], [40, 59, 64, 67, 71], [45, 57, 60, 64, 69], [38, 57, 60, 66, 69]], away: [[36, 55, 60, 64, 71], [38, 57, 60, 66, 69], [35, 59, 62, 66, 69], [40, 59, 62, 67, 71]] }, // G: a rumba, as they play it in Gràcia
    Mood { bpm: 98.0, swing: 0.08, chords: [[45, 57, 60, 64, 69], [43, 55, 59, 62, 67], [41, 57, 60, 65, 69], [40, 56, 59, 64, 68]], away: [[38, 57, 60, 65, 69], [43, 55, 59, 65, 71], [36, 55, 60, 64, 67], [40, 56, 59, 62, 68]] }, // A minor down to E, while the light turns to gold
    Mood { bpm: 80.0, swing: 0.16, chords: [[38, 57, 60, 64, 65], [43, 57, 59, 64, 65], [36, 55, 59, 62, 64], [45, 55, 58, 61, 64]], away: [[41, 57, 60, 64, 67], [40, 55, 59, 62, 67], [38, 57, 60, 64, 65], [45, 55, 59, 61, 65]] }, // D dorian, late
    Mood { bpm: 88.0, swing: 0.0, chords: [[40, 55, 59, 62, 66], [36, 55, 59, 64, 67], [45, 55, 60, 64, 67], [35, 54, 57, 62, 66]], away: [[45, 55, 60, 64, 67], [47, 57, 62, 66, 69], [36, 55, 59, 64, 67], [38, 57, 62, 64, 66]] }, // E minor, under the street
    Mood { bpm: 74.0, swing: 0.08, chords: [[42, 57, 61, 64, 69], [38, 57, 61, 66, 69], [45, 57, 61, 64, 69], [40, 56, 59, 64, 68]], away: [[35, 57, 62, 66, 69], [40, 56, 59, 64, 68], [45, 57, 61, 64, 68], [37, 56, 59, 65, 68]] }, // F sharp minor, with rain on the awnings
];
impl Mood { /// The chord of a bar: twice round the first four, once through the others, and home.
    fn chord(&self, bar: usize) -> [u8; 5] { if bar % 16 / 4 == 2 { self.away[bar % 4] } else { self.chords[bar % 4] } } }
fn hz(m: f32) -> f32 { 440.0 * 2f32.powf((m - 69.0) / 12.0) }
#[derive(Clone, Copy, PartialEq)] enum Kind { Organ, Bass, Vibes, Low, Slap, Shaker, Palms }
#[derive(Clone, Copy)] struct Note { kind: Kind, f: f32, t: f32, long: f32, g: f32, pan: f32, z: [f32; 2], /** part of the game, not of the band: heard even while the band is silent */ sting: bool }
/// A plucked string: a burst of noise that goes round and round and grows dull.
struct Pluck { d: [f32; 1024], n: usize, k: f32, i: usize, z: f32, g: f32, pan: f32, wait: f32, left: f32, keep: f32 }

pub struct Score { on: [f32; 2], heat: [f32; 2], mood: usize, want: usize, step: usize, bar: usize, due: f32, notes: Vec<Note>, plucks: Vec<Pluck>, seed: u32, motif: [Option<(u8, bool)>; 32] }
impl Score {
    pub fn new() -> Score { Score { on: [0.0; 2], heat: [0.0; 2], mood: DAY, want: DAY, step: 0, bar: 0, due: 0.0, notes: Vec::with_capacity(64), plucks: Vec::with_capacity(14), seed: 77, motif: [None; 32] } }
    pub fn ask(&mut self, on: f32, heat: f32, mood: usize) { self.on[1] = on; self.heat[1] = heat.clamp(0.0, 1.0); self.want = mood.min(5); if self.on[0] < 0.0005 && on > 0.0 { self.mood = self.want; self.step = 0; self.bar = 0; self.due = 0.0; self.heat[0] = self.heat[1].min(0.3); } }
    fn r(&mut self) -> f32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; self.seed as f32 / u32::MAX as f32 }
    fn sixteenth(&self) -> f32 { 60.0 / MOODS[self.mood].bpm / 4.0 }
    fn add(&mut self, kind: Kind, m: f32, g: f32, pan: f32, long: f32, wait: f32) { if self.notes.len() < 60 { self.notes.push(Note { kind, f: hz(m), t: -wait, long, g, pan, z: [0.0; 2], sting: false }); } }
    fn pluck(&mut self, m: f32, g: f32, pan: f32, wait: f32, keep: f32) {
        let p = RATE as f32 / hz(m) - 0.5; let n = (p as usize).clamp(8, 1023); let mut d = [0.0; 1024]; let mut s = 0.0; let soft = 0.25 + 0.4 * g.min(1.0); for q in d.iter_mut().take(n) { s += (self.r() * 2.0 - 1.0 - s) * soft; *q = s; } let mean = d[..n].iter().sum::<f32>() / n as f32; for q in d.iter_mut().take(n) { *q -= mean; }
        let new = Pluck { d, n, k: p.fract(), i: 0, z: 0.0, g, pan, wait: wait * RATE as f32, left: 2.6 * RATE as f32, keep }; if self.plucks.len() < 14 { self.plucks.push(new); } else if let Some(o) = self.plucks.iter_mut().min_by(|a, b| a.left.total_cmp(&b.left)) { *o = new; }
    }
    /// A few notes of the chord, from the next sixteenth on if the band is playing.
    pub fn sting(&mut self, k: u8, v: f32) {
        let c = MOODS[self.mood].chord(self.bar); let six = self.sixteenth(); let wait = if self.on[0] > 0.02 { self.due.max(0.0) / RATE as f32 } else { 0.0 }; let gap = if self.on[0] > 0.02 { six } else { 0.09 };
        let l: &[(usize, f32)] = match k { 0 => &[(3, 12.0), (4, 12.0)], 1 => &[(1, 12.0), (2, 12.0), (3, 12.0), (4, 12.0), (1, 24.0)], _ => &[(1, 12.0), (3, 12.0), (2, 12.0), (4, 12.0), (3, 12.0), (1, 24.0), (3, 24.0)] };
        for (i, (n, up)) in l.iter().enumerate() { let last = i + 1 == l.len(); self.notes.push(Note { kind: Kind::Vibes, f: hz(c[*n] as f32 + up), t: -(wait + i as f32 * gap), long: if last { 2.4 } else { 1.2 }, g: v * if last { 0.42 } else { 0.30 }, pan: -0.3 + 0.12 * i as f32, z: [0.0; 2], sting: true }); }
        if k > 1 { let at = wait + (l.len() - 1) as f32 * gap; for n in 1..5 { self.notes.push(Note { kind: Kind::Organ, f: hz(c[n] as f32), t: -at, long: 1.6, g: v * 0.12, pan: 0.0, z: [0.0; 2], sting: true }); } }
    }
    /// Four bars of tune, made once and then come back to: a, a, b, a.
    fn compose(&mut self) { let busy = 0.16 + 0.34 * self.heat[0]; let mut at = 2u8; for i in 0..32 { let strong = i % 4 == 0; let p = if strong { busy * 1.7 } else if i % 2 == 0 { busy } else { busy * 0.45 }; self.motif[i] = if self.r() < p && !(i % 16 > 12) { let move_ = (self.r() * 3.0) as i32 - 1; at = (at as i32 + move_).clamp(1, 4) as u8; Some((at, self.r() < 0.25)) } else { None }; } }
    fn play(&mut self) {
        let heat = self.heat[0]; let s = self.step; if s == 0 { self.mood = self.want; if self.bar % 16 == 0 || self.bar % 16 == 8 && self.r() < 0.5 { self.compose(); } } let m = &MOODS[self.mood]; let c = m.chord(self.bar); let six = self.sixteenth(); let late = if s % 2 == 1 { m.swing * six } else { 0.0 }; let lift = |from: f32, wide: f32| ((heat - from) / wide).clamp(0.0, 1.0); let human = (self.r() - 0.5) * 0.008 + 0.004; let night = self.mood == NIGHT || self.mood == RAIN; let deep = self.mood == BELOW; let fill = self.bar % 4 == 3 && s >= 12; let rests = self.bar % 32 / 2 == 14; // for two bars in thirty-two the drums hold their breath
        // the organ: a whole bar at a time
        if s == 0 { for n in 1..5 { let g = 0.055 * (1.0 - 0.35 * heat); self.add(Kind::Organ, c[n] as f32, g, [-0.5, 0.35, -0.2, 0.5][n - 1], six * 16.0, 0.0); } }
        // guitar: picked while it is quiet, strummed with the back of the hand when it is not
        let pick = lift(0.05, 0.12) * (1.0 - lift(0.55, 0.2)); let strum = lift(0.45, 0.25); if pick > 0.02 { let l: [usize; 16] = [1, 0, 3, 0, 2, 0, 4, 0, 1, 0, 3, 2, 0, 4, 0, 3]; let n = l[(s + (self.bar % 2) * 2) % 16]; if n > 0 && (heat > 0.18 || s % 4 == 0 || s % 4 == 2 && self.bar % 2 == 0) { let v = 0.20 * pick * (0.7 + 0.5 * self.r()) * if s % 8 == 0 { 1.25 } else { 1.0 }; self.pluck(c[n] as f32, v, -0.28, late + human, 0.9965); } }
        if strum > 0.02 && !night { let hits: [f32; 16] = [1.0, 0.0, 0.35, 0.85, 0.0, 0.4, 0.9, 0.0, 0.45, 0.0, 0.85, 0.35, 0.95, 0.0, 0.6, 0.4]; let v = hits[s]; if v > 0.0 && (strum > 0.6 || v > 0.5) { let dead = s == 4 || s == 12; for n in 0..3 { let k = if s % 4 == 2 { 4 - n } else { 2 + n }; self.pluck(c[k] as f32, 0.13 * v * strum, -0.32, late + human + n as f32 * 0.009, if dead { 0.93 } else { 0.990 }); } } }
        let bass = lift(0.22, 0.18); if bass > 0.02 { let root = c[0] as f32; let fifth = if root > 40.0 { root - 5.0 } else { root + 7.0 }; let n = if night || deep { match s { 0 => Some(root), 10 => Some(fifth), 14 if heat > 0.5 => Some(root + 12.0), _ => None } } else { match s { 0 => Some(root), 6 => Some(fifth), 8 if heat > 0.6 => Some(root), 11 if heat > 0.75 => Some(root + 12.0), 14 => Some(m.chord(self.bar + 1)[0] as f32 - if fill { 2.0 } else { 0.0 }), _ => None } }; if let Some(n) = n { self.add(Kind::Bass, n, 0.30 * bass, 0.0, six * 3.4, late + human); } }
        // hands: shaker, then cajón, then palms against the beat
        let shake = lift(0.34, 0.2); if shake > 0.02 && !deep && !rests { let v = [0.9, 0.35, 0.6, 0.45][s % 4]; self.add(Kind::Shaker, 60.0, 0.075 * shake * v, 0.45, 0.05, late); }
        let box_ = lift(0.42, 0.22); if box_ > 0.02 && !rests { let low = matches!(s, 0 | 7 | 10) || s == 3 && heat > 0.8; let slap = matches!(s, 4 | 12) || fill && s % 2 == 1; if low { self.add(Kind::Low, 0.0, 0.42 * box_ * if s == 0 { 1.0 } else { 0.7 }, 0.0, 0.2, late); } if slap && !deep { self.add(Kind::Slap, 0.0, 0.20 * box_ * if s == 4 || s == 12 { 1.0 } else { 0.6 }, 0.12, 0.12, late); } }
        let palms = lift(0.66, 0.2); if palms > 0.02 && !night && !deep && matches!(s, 2 | 6 | 10 | 14 | 15) { let v = if s == 15 { 0.6 } else { 1.0 }; self.add(Kind::Palms, 0.0, 0.13 * palms * v, -0.5, 0.08, late + human); self.add(Kind::Palms, 0.0, 0.11 * palms * v, 0.55, 0.08, late + human + 0.011); }
        // the tune, now and then
        let form = self.bar % 8; let tune = lift(0.12, 0.25) * if night { 0.8 } else { 1.0 }; if tune > 0.02 && (2..8).contains(&form) && form != 5 { let i = (self.bar % 2) * 16 + s; if let Some((n, high)) = self.motif[i] { let up = if high && heat > 0.4 { 24.0 } else { 12.0 }; let v = 0.13 * tune * (0.75 + 0.4 * self.r()); self.add(Kind::Vibes, c[n as usize] as f32 + up, v, 0.25, 1.5, late + human); } }
        // the guitar answers in the bar where the tune is silent: four notes down the chord, high up
        if form == 5 && tune > 0.02 && !deep && matches!(s, 4 | 6 | 8 | 11) && self.bar % 16 > 7 { let n = match s { 4 => 4, 6 => 3, 8 => 2, _ => 3 }; self.pluck(c[n] as f32 + 12.0, 0.15 * tune, 0.30, late + human, 0.9955); }
        self.step += 1; if self.step == 16 { self.step = 0; self.bar += 1; }
    }
    /// Adds a block of music. What rings for the game itself goes to `game`, and is heard whatever else plays.
    pub fn block(&mut self, music: &mut [[f32; 2]], send: &mut [f32], game: &mut [[f32; 2]]) {
        let n = music.len(); let dt = n as f32 / RATE as f32; self.on[0] += (self.on[1] - self.on[0]) * (1.0 - (-dt / if self.on[1] > self.on[0] { 1.6 } else { 0.7 }).exp()); self.heat[0] += (self.heat[1] - self.heat[0]) * (1.0 - (-dt / if self.heat[1] > self.heat[0] { 1.4 } else { 3.5 }).exp());
        if self.on[0] > 0.0004 { self.due -= n as f32; while self.due <= 0.0 { self.play(); self.due += self.sixteenth() * RATE as f32; } } else if self.on[1] <= 0.0 { self.plucks.clear(); self.notes.retain(|q| q.sting); }
        let on = self.on[0]; let step = 1.0 / RATE as f32;
        for p in &mut self.plucks { let (l, r) = ((1.0 - p.pan).sqrt() * p.g * on, (1.0 + p.pan).sqrt() * p.g * on); for i in 0..n { if p.wait > 0.0 { p.wait -= 1.0; continue; } let x = p.d[p.i]; let y = p.d[(p.i + 1) % p.n]; let v = x + (y - x) * p.k; let w = (v + p.z) * 0.5 * p.keep; p.z = v; p.d[p.i] = w; p.i = (p.i + 1) % p.n; p.left -= 1.0; let v = v * (p.left / 2400.0).clamp(0.0, 1.0); music[i][0] += v * l; music[i][1] += v * r; send[i] += v * p.g * on * 0.18; } }
        self.plucks.retain(|p| p.left > 0.0); let mut seed = self.seed;
        for q in &mut self.notes {
            let k = if q.sting { 1.0 } else { on }; let (l, r, wet) = ((1.0 - q.pan).sqrt() * q.g * k, (1.0 + q.pan).sqrt() * q.g * k, q.g * k * match q.kind { Kind::Vibes => 0.35, Kind::Organ => 0.25, Kind::Palms | Kind::Slap => 0.2, _ => 0.0 }); let w = TAU * q.f; let out: &mut [[f32; 2]] = if q.sting { &mut *game } else { &mut *music };
            for i in 0..n { q.t += step; let t = q.t; if t < 0.0 { continue; } let mut hiss = || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed as f32 / u32::MAX as f32 * 2.0 - 1.0 };
                let v = match q.kind {
                    Kind::Organ => { let e = (t / 0.7).min(1.0) * ((q.long + 0.9 - t) / 1.2).clamp(0.0, 1.0); (((w * 1.0015 * t).sin() + (w * 0.9985 * t).sin()) * 0.5 + 0.22 * (w * 2.0 * t).sin() + 0.08 * (w * 3.0 * t).sin()) * e }
                    Kind::Bass => { let e = (t * 180.0).min(1.0) * (-t * 2.6).exp() * ((q.long - t) * 30.0).clamp(0.0, 1.0); (((w * t).sin() + 0.45 * (w * 2.0 * t).sin() * (-t * 5.0).exp() + 0.2 * (w * 3.0 * t).sin() * (-t * 9.0).exp()) * 1.3).tanh() * e }
                    Kind::Vibes => { let e = (t * 500.0).min(1.0) * (-t * 2.4 / q.long.max(0.5) * 1.3).exp() * ((q.long * 1.6 - t) * 8.0).clamp(0.0, 1.0); ((w * t).sin() * (1.0 + 0.14 * (t * 33.0).sin()) + 0.22 * (w * 4.0 * t).sin() * (-t * 9.0).exp() + 0.07 * (w * 9.9 * t).sin() * (-t * 28.0).exp()) * e }
                    Kind::Low => { let f = 62.0 * t + 1.1 * (1.0 - (-t * 38.0).exp()); q.z[0] += (hiss() - q.z[0]) * 0.12; (TAU * f).sin() * (-t * 17.0).exp() + q.z[0] * (-t * 130.0).exp() * 0.8 }
                    Kind::Slap => { let x = hiss(); q.z[0] += (x - q.z[0]) * 0.45; q.z[1] += (q.z[0] - q.z[1]) * 0.09; (q.z[0] - q.z[1]) * (-t * 34.0).exp() * 1.2 + (TAU * 210.0 * t).sin() * (-t * 48.0).exp() * 0.5 }
                    Kind::Shaker => { let x = hiss(); q.z[0] += (x - q.z[0]) * 0.55; (x - q.z[0]) * (t * 90.0).min(1.0) * (-t * 42.0).exp() }
                    Kind::Palms => { let x = hiss(); q.z[0] += (x - q.z[0]) * 0.32; q.z[1] += (q.z[0] - q.z[1]) * 0.12; let e = (-t * 60.0).exp() + if t > 0.009 { (-(t - 0.009) * 75.0).exp() * 0.7 } else { 0.0 }; (q.z[0] - q.z[1]) * e * 1.5 }
                }; out[i][0] += v * l; out[i][1] += v * r; send[i] += v * wet; }
        }
        self.seed = seed; self.notes.retain(|q| q.t < match q.kind { Kind::Organ => q.long + 0.9, Kind::Bass => q.long, Kind::Vibes => q.long * 1.6, _ => 0.35 });
    }
}
/// Which mood suits the hour and the place.
pub fn mood(h: f32, below: bool, rain: f32, sunset: f32) -> usize { if below { BELOW } else if rain > 0.45 { RAIN } else if !(6.5..sunset + 0.8).contains(&h) { NIGHT } else if h > sunset - 1.8 { GOLDEN } else if h < 11.0 { MORNING } else { DAY } }
