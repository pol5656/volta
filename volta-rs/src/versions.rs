// The same tunes for each season. The melody stays as it was written, note for note; what changes is who plays it, how fast, in which key and over which beat.
// Spring: a cobla in the square, flute and oboe over plucked strings; at night a harp. Summer: a rumba with palms and bongos; at night a bossa nova. Autumn: the day tunes in minor, cello, viola and piano with brushes. Winter: a music box, sleigh bells, a horn and long strings.
// Everything still follows `heat`: standing still one hears little more than the melody and its chords, and at speed the whole band. Every few tunes the first version comes back.
use super::*;

pub const SPRING: usize = 0; pub const SUMMER: usize = 1; pub const AUTUMN: usize = 2; pub const WINTER: usize = 3;
/// How far each season moves the key, in semitones.
pub(super) const KEYS: [f32; 4] = [2.0, 0.0, -3.0, -2.0];
/// The speed against the first version: of the tunes of the day, of those of the night, and of whatever is made up.
const PACE: [[f32; 3]; 4] = [[1.04, 0.96, 1.04], [1.06, 1.46, 1.06], [0.80, 0.94, 0.92], [0.90, 0.88, 0.90]];
/// The two tunes of the day over the chords of the minor key that shares their notes: E minor for the market, B minor for the shutters.
const MINOR: [[[u8; 5]; 16]; 2] = [
    [[40, 55, 59, 62, 67], [35, 57, 62, 66, 69], [36, 55, 59, 64, 67], [45, 55, 60, 64, 67], [40, 59, 62, 64, 67], [45, 57, 60, 64, 69], [36, 55, 60, 64, 69], [35, 57, 63, 66, 69], [36, 55, 59, 64, 67], [38, 57, 62, 66, 69], [35, 57, 62, 66, 69], [40, 55, 59, 64, 67], [45, 55, 60, 64, 67], [35, 57, 62, 66, 69], [40, 55, 59, 64, 67], [35, 57, 62, 64, 69]],
    [[35, 57, 62, 66, 69], [42, 57, 61, 64, 69], [43, 59, 62, 66, 69], [40, 55, 59, 62, 67], [35, 57, 62, 66, 69], [40, 55, 59, 62, 67], [43, 59, 62, 64, 67], [42, 58, 61, 64, 66], [43, 59, 62, 67, 71], [42, 57, 61, 64, 69], [42, 57, 61, 66, 69], [35, 57, 62, 66, 69], [40, 55, 59, 62, 67], [45, 55, 61, 64, 67], [35, 57, 62, 66, 69], [42, 57, 61, 64, 69]],
];
fn lift(x: f32, from: f32, wide: f32) -> f32 { ((x - from) / wide).clamp(0.0, 1.0) }

impl Score {
    /// Whether the tune is played as it was at first: twice out of six.
    pub(super) fn plain(&self) -> bool { self.turn % 6 > 3 }
    pub(super) fn pace(&self) -> f32 { let l = PACE[self.season[0]]; if self.wing.up { return [1.02, 1.07, 0.90, 0.92][self.season[0]]; } match self.tune() { Some(_) if self.plain() => 1.0, Some(t) => l[t.jazz as usize], None => l[2] } }
    pub(super) fn key(&self) -> f32 { if self.tune().is_some() && self.plain() { 0.0 } else { KEYS[self.season[0]] } }
    /// The chord of a bar of the tune, as the season has it.
    pub(super) fn dressed(&self, t: &'static Tune, bar: usize) -> [u8; 5] { let c = match book(self.mood) { Some(b) if self.season[0] == AUTUMN && !t.jazz && !self.plain() => MINOR[b[self.turn & 1] - 2][bar % 16], _ => t.chords[bar % 16] }; c.map(|m| (m as f32 + self.key()) as u8) }
    /// Who has the melody of what is made up on the spot.
    pub(super) fn voice(&self) -> Kind { [Kind::Flute, Kind::Marimba, Kind::Keys, Kind::Celesta][self.season[0]] }

    /// One quaver of a tune in the clothes of the season. Three times round: the melody, something made up over it, and the melody with somebody else.
    pub(super) fn version(&mut self) {
        let Some(t) = self.tune() else { return }; let (season, heat, s, round, bar, q) = (self.season[0], self.heat[0], self.step, self.bar / 16 % 3, self.bar % 16, self.sixteenth()); let night = t.jazz; let c = self.chord(bar); let next = self.chord(bar + 1); let n = |k: usize| c[k] as f32; let last = bar == 15;
        let swing = match (season, night) { (SPRING, false) => 0.04, (SUMMER, _) => 0.0, (SPRING, _) => 0.12, (AUTUMN, _) => 0.30, _ => 0.32 }; let late = if s % 2 == 1 { swing * q } else { 0.0 } + 0.004 + (self.r() - 0.5) * if night { 0.016 } else { 0.009 }; let root = n(0); let fifth = if root > 40.0 { root - 5.0 } else { root + 7.0 };
        match (season, night) {
            (SPRING, false) => { // tum, ta-ta: the drum of the flabiol, plucked basses, and chords after the beat
                if s % 4 == 0 { self.add(Kind::Bass, if s == 0 { root } else { fifth }, 0.21, 0.0, 0.9 * q, late); } if s % 4 == 2 || heat > 0.5 && s % 4 == 3 { for k in 1..5 { self.pluck(n(k), 0.085, -0.45 + 0.2 * k as f32, late + 0.004 * k as f32, 0.962); } if heat > 0.25 { self.blow(Who::Clarinet, n(3), 0.030, 0.4, 0.40 * q, late, 0); self.blow(Who::Horn, n(1), 0.034, 0.5, 0.40 * q, late, 0); } }
                let drum = lift(heat, 0.10, 0.25); if drum > 0.02 && matches!(s, 0 | 3 | 4 | 6 | 7) { self.add(Kind::Bongo, 74.0, 0.070 * drum * if s % 4 == 0 { 1.2 } else { 0.7 }, 0.30, 0.1, late); } let ring = lift(heat, 0.45, 0.25); if ring > 0.02 { self.add(Kind::Bells, 60.0, 0.022 * ring * [1.0, 0.4, 1.3, 0.5][s % 4], -0.4, 0.1, late); if matches!(s, 0 | 5) { self.add(Kind::Low, 0.0, 0.18 * ring, 0.0, 0.2, late); } }
                // a bird in the tree over the band has something to add
                if bar % 8 == 7 && s == 4 && self.r() < 0.8 { for i in 0..5 { let m = n(3 + i % 2) + 24.0; self.blow(Who::Flute, m.min(94.0), 0.030, -0.6, 0.09, late + i as f32 * 0.095, 0); } }
            }
            (SPRING, true) => { // a harp that goes up and comes down again
                let l = [n(0) + 12.0, n(1), n(2), n(3), n(4), n(1) + 12.0, n(4), n(2)]; self.pluck(l[s], 0.105 * if s == 0 { 1.25 } else { 0.9 }, -0.35 + 0.09 * s as f32, late, 0.9975); if s == 0 { self.add(Kind::Bass, root, 0.19, 0.0, 6.0 * q, late); for k in 1..4 { self.blow(Who::Viola, n(k), 0.026, -0.4 + 0.25 * k as f32, 8.0 * q, 0.0, 0); } } if heat > 0.42 && s == 4 { self.add(Kind::Bass, fifth, 0.15, 0.0, 3.0 * q, late); } if heat > 0.3 && s % 4 == 2 { self.add(Kind::Brush, 60.0, 0.030, 0.35, 1.8 * q, late); }
            }
            (SUMMER, false) => { // the ventilador: the hand goes down, slaps the strings and comes up again
                let strum = 0.45 + 0.55 * lift(heat, 0.15, 0.3); let hard = [1.0, 0.35, 0.75, 0.9, 0.45, 0.85, 0.8, 0.5][s]; let up = s % 2 == 1; for i in 0..3 { let k = if up { 4 - i } else { 2 + i }; self.pluck(n(k), 0.085 * hard * strum, -0.34, late + i as f32 * 0.008, if matches!(s, 2 | 6) { 0.955 } else { 0.988 }); } if heat > 0.55 { self.pluck(n(4), 0.045, 0.34, late + 0.5 * q, 0.975); }
                let b = match s { 0 => Some(root), 3 => Some(fifth), 6 => Some(next[0] as f32), _ => None }; if let Some(b) = b { self.add(Kind::Bass, b, 0.25, 0.0, 1.7 * q, late); }
                let hands = lift(heat, 0.14, 0.25); if hands > 0.02 && !last { if matches!(s, 0 | 3 | 6) { self.add(Kind::Low, 0.0, 0.25 * hands * if s == 0 { 1.1 } else { 0.8 }, 0.0, 0.2, late); } if matches!(s, 2 | 6) { self.add(Kind::Slap, 0.0, 0.11 * hands, 0.12, 0.12, late); } for (i, m) in [(0.0, [76.0, 76.0, 69.0, 76.0][s % 4]), (0.5, [0.0, 76.0, 69.0, 69.0][s % 4])] { if m > 0.0 { self.add(Kind::Bongo, m, 0.075 * hands * if i == 0.0 { 1.0 } else { 0.6 }, 0.42, 0.1, late + i * q); } } }
                let palms = lift(heat, 0.34, 0.25); if palms > 0.02 { if s % 2 == 1 { self.add(Kind::Palms, 0.0, 0.070 * palms, 0.55, 0.08, late); } else { self.add(Kind::Palms, 0.0, 0.085 * palms * if s % 4 == 2 { 1.3 } else { 0.8 }, -0.5, 0.08, late); } }
            }
            (SUMMER, true) => { // thumb and fingers, and a shaker like the sea on the sand
                let hit: &[usize] = if bar % 2 == 0 { &[0, 3, 6] } else { &[2, 5] }; if hit.contains(&s) { for k in 1..5 { self.pluck(n(k), 0.092, -0.32, late + 0.003 * k as f32, 0.991); } } if s % 4 == 0 { self.add(Kind::Bass, if s == 0 { root } else { fifth }, 0.22, 0.0, 2.6 * q, late); } if s % 4 == 3 && heat > 0.3 { self.add(Kind::Bass, if s == 3 { fifth } else { next[0] as f32 }, 0.13, 0.0, 0.8 * q, late); }
                self.add(Kind::Shaker, 60.0, (0.026 + 0.030 * heat) * [1.0, 0.5, 0.75, 1.15][s % 4], 0.45, 0.05, late); let rim: &[usize] = if bar % 2 == 0 { &[0, 3, 6] } else { &[2, 4] }; let k = lift(heat, 0.16, 0.25); if k > 0.02 { if rim.contains(&s) { self.add(Kind::Bongo, 86.0, 0.050 * k, 0.2, 0.05, late); } if matches!(s, 0 | 3 | 4 | 7) { self.add(Kind::Low, 0.0, 0.11 * k, 0.0, 0.2, late); } } if s % 2 == 0 && heat > 0.5 { self.add(Kind::Ride, 60.0, 0.018, 0.4, 0.4, late); }
            }
            (AUTUMN, _) => { // the piano lets its chords fall one note at a time, like leaves
                let v = if night { 0.090 } else { 0.082 }; let l: &[(usize, usize)] = match bar % 4 { 0 => &[(0, 1), (0, 3), (3, 4), (5, 2)], 1 => &[(0, 1), (2, 4), (4, 3), (6, 2)], 2 => &[(0, 1), (0, 2), (1, 4), (4, 3)], _ => &[(0, 1), (0, 4), (3, 3), (6, 2)] }; for (_, k) in l.iter().filter(|h| h.0 == s) { self.add(Kind::Keys, n(*k), v, -0.32 + 0.06 * *k as f32, 3.6 * q, late + 0.006 * *k as f32); }
                let walk = heat > 0.42; let b = match (s, walk) { (0, _) => Some(root), (4, _) => Some(fifth), (2, true) => Some(n(1) - 12.0), (6, true) => Some(next[0] as f32 + if next[0] as f32 > root { -1.0 } else { 1.0 }), _ => None }; if let Some(b) = b { self.add(Kind::Bass, b, if s == 0 { 0.24 } else { 0.18 }, 0.0, if walk { 1.9 * q } else { 3.7 * q }, late); }
                if s % 4 == 0 { self.add(Kind::Brush, 60.0, 0.030 + 0.022 * heat, 0.35, 3.6 * q, late); } if matches!(s, 2 | 6) { self.add(Kind::Shaker, 60.0, 0.045, 0.3, 0.05, late); } let ride = lift(heat, 0.24, 0.3); if ride > 0.02 && matches!(s, 0 | 2 | 3 | 4 | 6 | 7) { self.add(Kind::Ride, 60.0, 0.024 * ride, 0.45, 0.5, late); } if heat > 0.6 && matches!(s, 0 | 5) { self.add(Kind::Low, 0.0, 0.13, 0.0, 0.2, late); }
                if bar % 8 == 7 && s >= 2 && round != 1 { self.add(Kind::Vibes, n(4 - (s - 2) % 4) + if s < 6 { 24.0 } else { 12.0 }, 0.040, 0.35 - 0.1 * s as f32, 1.6, late); }
            }
            _ => { // the music box goes round, and somebody passes with a sleigh
                let l = if bar % 2 == 0 { [1, 3, 4, 3, 2, 4, 3, 4] } else { [2, 4, 3, 4, 1, 3, 4, 2] }; if !night || s % 2 == 0 || heat > 0.35 { self.add(Kind::Celesta, n(l[s]) + 12.0, 0.036 * if s % 4 == 0 { 1.3 } else { 0.9 }, -0.45 + 0.1 * s as f32, 1.1, late); }
                if s == 0 { self.blow(Who::Cello, root.max(36.0), 0.075, 0.25, 7.6 * q, 0.0, 0); for k in 1..5 { self.blow(Who::Viola, n(k), 0.030 + 0.014 * heat, -0.5 + 0.2 * k as f32, 8.0 * q, 0.0, 0); } } let b = match s { 0 => Some(root), 4 if heat > 0.2 => Some(fifth), 7 if heat > 0.5 => Some(next[0] as f32), _ => None }; if let Some(b) = b { self.add(Kind::Bass, b, 0.17, 0.0, 1.6 * q, late); }
                let sleigh = lift(heat, 0.14, 0.3) * if night { 0.55 } else { 1.0 }; if sleigh > 0.02 && !last { if s % 2 == 0 || heat > 0.6 { self.add(Kind::Bells, 60.0, 0.050 * sleigh * [1.2, 0.35, 0.8, 0.45][s % 4], 0.4, 0.2, late); } if !night && matches!(s, 0 | 4) { self.add(Kind::Low, 0.0, 0.15 * sleigh, 0.0, 0.2, late); } if s == 4 { self.add(Kind::Brush, 60.0, 0.040 * sleigh, -0.3, 2.0 * q, late); } }
                // the horn, from the other end of the street
                if round != 2 && bar % 4 == 3 && matches!(s, 2 | 4) { let m = n(if s == 2 { 3 } else { 4 }); self.blow(Who::Horn, if m > 69.0 { m - 12.0 } else { m }, 0.050, 0.5, if s == 2 { 1.8 * q } else { 3.4 * q }, late, 4); }
            }
        }
        if s == 0 && season != WINTER { for k in 1..5 { self.add(Kind::Organ, n(k), if night { 0.012 } else { 0.016 }, [-0.5, 0.35, -0.2, 0.5][k - 1], 8.0 * q, 0.0); } }
        let here = (bar * 8 + s) as u8; let key = self.key(); if round != 1 { if let Some(&(_, m, long)) = t.air.iter().find(|a| a.0 == here) { self.sing(season, night, round == 2, m as f32 + key, long as f32, late, q); } } else { self.wander(season, night, t, bar, s, c, late, q); }
        self.step += 1; if self.step == 8 { self.step = 0; self.bar += 1; if self.bar == 48 { self.bar = 0; self.turn += 1; } }
    }
    /// A note of the melody. `other`: the second time, by somebody else.
    #[allow(clippy::too_many_arguments)] fn sing(&mut self, season: usize, night: bool, other: bool, m: f32, long: f32, late: f32, q: f32) {
        let v = 0.88 + 0.2 * self.r(); let len = long * q; let dur = if long > 3.5 { len - 0.45 * q } else { len }; let grace = long > 1.5 && self.r() < 0.4; let low = |m: f32, top: f32| if m > top { m - 12.0 } else { m };
        match (season, night, other) {
            (SPRING, _, false) => { let w = if grace { self.blow(Who::Flute, m + 2.0, 0.080 * v, 0.12, 0.07, late, 9); 0.065 } else { 0.0 }; self.blow(Who::Flute, m, 0.122 * v, 0.12, dur - w, late + w, 9); }
            (SPRING, _, true) => { self.blow(Who::Oboe, m, 0.105 * v, 0.15, dur, late, 9); if long > 2.5 { self.blow(Who::Flute, low(m + 12.0, 94.0), 0.040 * v, -0.3, dur * 0.8, late + 0.5 * q, 8); } }
            (SUMMER, false, false) => { self.add(Kind::Marimba, m, 0.150 * v, 0.20, 0.9, late); if long > 2.5 { for k in 1..(long as i32).min(5) { self.add(Kind::Marimba, m, 0.075 * v, 0.20, 0.6, late + k as f32 * q); } } self.add(Kind::Flute, m, 0.060 * v, 0.05, len * 0.9, late); }
            (SUMMER, false, true) => { self.blow(Who::Clarinet, m, 0.105 * v, 0.18, dur * if long < 1.5 { 0.7 } else { 1.0 }, late, 9); self.pluck(m, 0.110 * v, 0.30, late, 0.992); }
            (SUMMER, true, false) => self.blow(Who::Clarinet, m - 12.0, 0.140 * v, 0.18, dur, late, 9), (SUMMER, true, true) => { self.blow(Who::Flute, m, 0.100 * v, 0.18, dur, late, 9); self.add(Kind::Vibes, m, 0.040 * v, -0.2, 1.4, late); }
            (AUTUMN, _, false) => self.blow(Who::Cello, low(m - 12.0, 58.0), 0.165 * v, 0.10, dur, late, 9),
            (AUTUMN, _, true) => { self.blow(Who::Clarinet, low(m, 79.0), 0.125 * v, 0.18, dur, late, 9); self.blow(Who::Viola, low(m - 12.0, 71.0), 0.050 * v, -0.25, dur, late, 8); }
            (_, _, false) => { self.add(Kind::Celesta, m, 0.135 * v, 0.12, 1.6, late); if long > 1.5 { self.add(Kind::Celesta, m + 12.0, 0.040 * v, 0.2, 1.4, late + 0.01); } if long > 3.5 { self.add(Kind::Celesta, m - 5.0, 0.040 * v, 0.0, 1.2, late + q); } }
            _ => { self.blow(Who::Horn, low(m - 12.0, 74.0), 0.150 * v, 0.20, dur, late, 9); self.add(Kind::Celesta, m + 12.0, 0.034 * v, -0.2, 1.3, late); }
        }
    }
    /// Something made up over the chords, in short phrases with a breath after each, that touches the melody at the start of a bar.
    #[allow(clippy::too_many_arguments)] fn wander(&mut self, season: usize, night: bool, t: &'static Tune, bar: usize, s: usize, c: [u8; 5], late: f32, q: f32) {
        let heat = self.heat[0]; if bar % 4 == 3 && s >= 3 { return; } let p = [0.75, 0.30, 0.55, 0.45, 0.60, 0.35, 0.45, 0.25][s] * (0.70 + 0.4 * heat); if self.r() >= p { return; } let here = (bar * 8) as u8;
        let m = match t.air.iter().find(|a| a.0 == here && s == 0) { Some(a) => a.1 as f32 + self.key(), None => { let step = (self.r() * 3.0) as i32 - 1; self.at = (self.at + if step == 0 { 1 } else { step }).clamp(1, 8); let k = self.at as usize; if k > 4 { c[k - 4] as f32 + 24.0 } else { c[k] as f32 + 12.0 } } }; let m = if m > 88.0 { m - 12.0 } else { m }; let v = 0.62 + 0.4 * self.r();
        match (season, night) { (SPRING, _) => { self.pluck(m, 0.170 * v, 0.25, late, 0.994); if s % 4 == 2 { self.blow(Who::Flute, m + if m < 82.0 { 12.0 } else { 0.0 }, 0.040 * v, -0.3, 0.5 * q, late, 8); } } (SUMMER, false) => { self.pluck(m, 0.200 * v, 0.28, late, 0.9945); if heat > 0.5 && self.r() < 0.4 { self.pluck(m + 2.0, 0.130 * v, 0.28, late + 0.5 * q, 0.993); } } (SUMMER, _) => self.add(Kind::Vibes, m, 0.115 * v, 0.22, 1.4, late), (AUTUMN, _) => self.add(Kind::Keys, m, 0.120 * v, 0.20, 2.2 * q, late), _ => self.add(Kind::Celesta, m, 0.105 * v, 0.18, 1.3, late) }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    /// A minute of a season, as loud as the desk gets it.
    fn play(season: usize, mood: usize, heat: f32, high: f32, secs: usize) -> Vec<[f32; 2]> {
        crate::band::load(); let mut s = Score::new(); s.turn = 1; s.year(season); s.sky(high, 0.0); s.ask(1.0, heat, mood); let mut all = Vec::new(); let b = 256; for _ in 0..secs * RATE as usize / b { let mut m = vec![[0.0; 2]; b]; let (mut a, mut h, mut g) = (vec![0.0; b], vec![0.0; b], vec![[0.0; 2]; b]); s.block(&mut m, &mut a, &mut h, &mut g); all.extend(m); } all
    }
    /// Every tune sounds in every season, none is much louder than another, and none goes over the edge. VOLTA_TAPES names a folder to keep them in, for ears.
    #[test] fn every_season_has_its_music() {
        let keep = std::env::var("VOLTA_TAPES").ok(); let mut loud = Vec::new(); let secs = if keep.is_some() { 80 } else { 24 };
        let l: Vec<_> = (0..4).flat_map(|y| [(MORNING, 0.55, 0.0, "day"), (NIGHT, 0.45, 0.0, "night"), (GOLDEN, 0.6, 0.0, "gold"), (DAY, 0.5, 1.0, "sky"), (DAY, 0.05, 0.0, "still")].map(|q| (y, q))).collect();
        let done: Vec<_> = std::thread::scope(|t| l.iter().map(|&(y, (mood, heat, high, name))| t.spawn(move || (y, name, play(y, mood, heat, high, secs)))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        for (y, name, v) in &done { let most = v.iter().flatten().fold(0.0f32, |a, b| a.max(b.abs())); let rms = (v.iter().flatten().map(|x| x * x).sum::<f32>() / v.len() as f32 / 2.0).sqrt(); println!("{} {name}: {rms:.3}, at most {most:.2}", crate::year::NAMES[*y]); assert!(most.is_finite() && most < 1.3 && rms > 0.004, "{y} {name}: {rms} {most}"); loud.push((*name, rms));
            if let Some(d) = &keep { let n = v.len() as u32 * 4; let mut o = b"RIFF".to_vec(); o.extend((36 + n).to_le_bytes()); o.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0"); o.extend(RATE.to_le_bytes()); o.extend((RATE * 4).to_le_bytes()); o.extend(b"\x04\0\x10\0data"); o.extend(n.to_le_bytes()); for x in v.iter().flatten() { o.extend((((x * 1.6).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } std::fs::write(format!("{d}/{}-{name}.wav", crate::year::NAMES[*y].to_lowercase()), o).unwrap(); } }
        for name in ["day", "night"] { let l: Vec<f32> = loud.iter().filter(|q| q.0 == name).map(|q| q.1).collect(); let (a, b) = (l.iter().copied().fold(9.0, f32::min), l.iter().copied().fold(0.0, f32::max)); assert!(b < a * 2.2, "{name}: {l:?}"); }
    }
}
