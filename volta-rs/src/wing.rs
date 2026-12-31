// The song of the pigeon. High over the roofs the town's band gives way to flutes, oboe, horn and strings, and comes back on the way down.
// It is one melody, written as steps of a scale: by day the scale is major, by night minor, over chords that match bar by bar.
// Nothing is faded over: the height first changes who plays (drums leave, flutes join in the chords of the town's own tune); then a run of flutes leads over a half bar into the new song, in a key next to the old one, and the beat glides from one speed to the other. The town's tune waits at the phrase where it was left.
use super::*;

/// Where the score stands between the street (0) and the sky (1).
pub struct Wing { pub up: bool, pub high: [f32; 2], /** how steeply it climbs or falls, -1 to 1 */ pub lean: [f32; 2], /** steps until one song hands over to the other */ go: usize, kept: usize, dark: bool, key: f32, /** seconds in which the beat still glides */ pub drift: f32, pub pace: f32 }
impl Default for Wing { fn default() -> Wing { Wing { up: false, high: [0.0; 2], lean: [0.0; 2], go: 0, kept: 0, dark: false, key: 0.0, drift: 0.0, pace: 100.0 } } }
impl Wing { pub fn below(high: f32) -> Wing { Wing { high: [0.0, high], ..Default::default() } } }
const SCALES: [[f32; 7]; 2] = [[0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0], [0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0]];
/// The chords of the 32 bars, by letters: once for the day and once for the night.
const WAY: &[u8; 32] = b"abcdefdgabcdefsadgicdefgabcdedga";
fn chord(k: u8, dark: bool) -> [u8; 5] { match (k, dark) { (b'a', false) => [38, 57, 62, 66, 69], (b'b', false) => [37, 57, 61, 64, 69], (b'c', false) => [35, 57, 62, 66, 69], (b'd', false) => [43, 59, 62, 67, 71], (b'e', false) => [42, 57, 62, 66, 69], (b'f', false) => [40, 55, 59, 62, 67], (b'g', false) => [45, 57, 61, 64, 69], (b's', false) => [45, 57, 61, 64, 67], (_, false) => [42, 57, 61, 64, 69],
    (b'a', true) => [38, 57, 62, 65, 69], (b'b', true) => [40, 55, 60, 64, 67], (b'c', true) => [34, 58, 62, 65, 69], (b'd', true) => [43, 58, 62, 67, 70], (b'e', true) => [41, 57, 60, 65, 69], (b'f', true) => [43, 58, 62, 65, 67], (b'g', true) => [36, 55, 60, 64, 67], (_, true) => [45, 57, 60, 64, 69] } }
/// At which quaver, which step of the scale (0 is the D above middle C's octave), how long.
const AIR: &[(u16, i8, u8)] = &[
    (0, -3, 1), (1, 0, 3), (4, 4, 4), (8, 3, 1), (9, 2, 1), (10, 1, 4), (14, -1, 1), (15, 1, 1), (16, 2, 3), (19, 4, 1), (20, 5, 4), (24, 7, 2), (26, 6, 1), (27, 5, 1), (28, 3, 4), (32, 4, 3), (35, 2, 1), (36, 0, 2), (38, 2, 1), (39, 4, 1), (40, 5, 3), (43, 4, 1), (44, 3, 3), (47, 5, 1), (48, 7, 3), (51, 5, 1), (52, 7, 1), (53, 8, 1), (54, 9, 2), (56, 8, 6),
    (64, -3, 1), (65, 0, 3), (68, 4, 3), (71, 5, 1), (72, 6, 3), (75, 8, 1), (76, 6, 2), (78, 4, 1), (79, 3, 1), (80, 2, 3), (83, 4, 1), (84, 5, 4), (88, 7, 3), (91, 8, 1), (92, 9, 2), (94, 7, 2), (96, 4, 4), (100, 2, 2), (102, 4, 2), (104, 3, 3), (107, 2, 1), (108, 3, 2), (110, 5, 2), (112, 4, 3), (115, 1, 1), (116, 1, 2), (118, -1, 2), (120, 0, 7),
    (128, 5, 2), (130, 7, 2), (132, 9, 4), (136, 8, 3), (139, 6, 1), (140, 8, 4), (144, 6, 2), (146, 8, 2), (148, 4, 4), (152, 7, 3), (155, 6, 1), (156, 4, 2), (158, 2, 2), (160, 5, 2), (162, 7, 2), (164, 9, 3), (167, 10, 1), (168, 11, 4), (172, 9, 2), (174, 8, 1), (175, 7, 1), (176, 10, 3), (179, 8, 1), (180, 7, 2), (182, 5, 2), (184, 4, 4), (188, 8, 4),
    (192, -3, 1), (193, 0, 3), (196, 4, 4), (200, 8, 3), (203, 6, 1), (204, 6, 3), (207, 4, 1), (208, 5, 3), (211, 7, 1), (212, 9, 4), (216, 10, 3), (219, 8, 1), (220, 7, 2), (222, 5, 2), (224, 7, 3), (227, 4, 1), (228, 2, 4), (232, 3, 2), (234, 5, 2), (236, 7, 2), (238, 8, 2), (240, 8, 3), (243, 6, 1), (244, 4, 4), (248, 7, 6),
];
fn lift(x: f32, from: f32, wide: f32) -> f32 { ((x - from) / wide).clamp(0.0, 1.0) }

impl Score {
    /// Beats a minute of what plays now.
    pub(super) fn bpm(&self) -> f32 { self.pace() * if self.wing.up { if self.wing.dark { 86.0 } else { 100.0 } } else { self.tune().map_or(MOODS[self.mood].bpm, |t| t.bpm) } }
    pub(super) fn sky_chord(&self, bar: usize) -> [u8; 5] { chord(WAY[bar % 32], self.wing.dark).map(|m| (m as f32 + self.wing.key) as u8) }
    /// A step of the scale as a note.
    fn tone(&self, k: i32) -> f32 { 74.0 + self.wing.key + SCALES[self.wing.dark as usize][k.rem_euclid(7) as usize] + 12.0 * k.div_euclid(7) as f32 }
    /// How much of a player of the street is left at this height: drums and bass go first.
    pub(super) fn thin(&self, kind: Kind) -> f32 { if self.wing.up { return 1.0; } let h = self.wing.high[0]; match kind { Kind::Low | Kind::Slap | Kind::Palms | Kind::Shaker | Kind::Bells | Kind::Bongo | Kind::Ride | Kind::Brush => 1.0 - lift(h, 0.02, 0.33), Kind::Bass => 1.0 - 0.8 * lift(h, 0.10, 0.35), _ => 1.0 - 0.35 * lift(h, 0.1, 0.35) } }
    /// What the hour and the tune of the street ask of the song: its scale, and the key nearest to the one just heard.
    fn dress(&mut self) { self.wing.dark = self.want == NIGHT; self.wing.key = match (self.wing.dark, self.mood) { (true, NIGHT) if self.turn & 1 == 1 => -3.0, (false, GOLDEN) => -2.0, _ => 0.0 } + versions::KEYS[self.season[0]].min(1.0); }
    /// Before each step: whether to change songs. The change falls on the next half bar that leaves time for a run up to it.
    pub(super) fn steer(&mut self) {
        let h = self.wing.high[0]; let per = if self.wing.up || self.tune().is_some() { 8 } else { 16 }; let q = per / 8; let half = per / 2; let want = if self.wing.up { h > 0.24 } else { h > 0.42 };
        if self.wing.go > 0 { self.wing.go -= 1; if self.wing.go == 0 && want != self.wing.up { self.wing.up = want; self.wing.drift = 7.0; self.step = 0; if want { self.wing.kept = self.bar; self.bar = 0; } else if self.mood != self.want { self.mood = self.want; self.bar = 0; } else { self.bar = self.wing.kept / 4 * 4; } } return; }
        if want == self.wing.up { return; } let mut left = half - self.step % half; if left < 3 * q { left += half; } self.wing.go = left; if want { self.dress(); }
        // the run: sixteenths, up to the first beat of the song, or down to the street
        let six = self.sixteenth() * q as f32 / 2.0; let n = (left / q * 2).min(10); let late = left as f32 * self.sixteenth() - n as f32 * six; for i in 0..n { let u = i as f32 / n as f32; let k = if want { 7 - n as i32 + i as i32 } else { 8 - i as i32 }; let m = self.tone(k); self.blow(Who::Flute, m, if want { 0.045 + 0.075 * u } else { 0.090 - 0.045 * u }, -0.35 + 0.7 * u, six * 1.02, late + i as f32 * six, 2); if want && i >= n / 2 { self.blow(Who::Clarinet, m - 12.0, 0.03 + 0.05 * u, 0.35 - 0.6 * u, six * 1.02, late + i as f32 * six, 3); } }
        let at = left as f32 * self.sixteenth(); if want { self.blow(Who::Flute, self.tone(7), 0.085, -0.3, 1.9, at, 2); self.blow(Who::Horn, self.tone(-7), 0.10, 0.25, 2.2, at, 0); self.blow(Who::Horn, self.tone(-3), 0.08, 0.3, 2.2, at, 0); self.add(Kind::Brush, 60.0, 0.10, 0.0, at + 1.2, 0.0); self.add(Kind::Low, 0.0, 0.30, 0.0, 0.2, at); }
    }
    /// The first to join, while the street still has its tune: two flutes in its chords, and violas.
    pub(super) fn breeze(&mut self) {
        let h = lift(self.wing.high[0], 0.04, 0.34); if h < 0.03 { return; } let wide = if self.tune().is_some() { 1 } else { 2 }; if self.step % wide != 0 { return; } let s = self.step / wide; let q = self.sixteenth() * wide as f32; let c = self.chord(self.bar); self.ripple(c, s, q, h * 0.9);
        if s == 0 { for k in 1..4 { self.blow(Who::Viola, c[k] as f32, 0.032 * h, -0.4 + 0.25 * k as f32, 8.0 * q, 0.0, 0); } }
    }
    /// Two flutes that share the chord between them, left and right, like wings.
    fn ripple(&mut self, c: [u8; 5], s: usize, q: f32, v: f32) {
        let k = if self.bar % 2 == 0 { [1, 3, 2, 4, 3, 2, 4, 3] } else { [2, 4, 3, 1, 4, 3, 2, 4] }[s]; let side = if s % 2 == 0 { -0.6 } else { 0.6 }; let m = c[k] as f32 + 12.0; let human = 0.004 + self.r() * 0.010; let g = 0.046 * v * [1.25, 0.8, 1.0, 1.1, 0.8, 1.0, 1.1, 0.8][s]; self.blow(Who::Flute, m, g, side, 0.42 * q, human, 0);
        if self.heat[0] > 0.45 && s % 2 == 1 { self.blow(Who::Flute, c[(k % 4) + 1] as f32 + 12.0, g * 0.6, -side, 0.30 * q, human + q * 0.5, 0); } if s % 2 == 0 { self.pluck(c[(k + 1) % 4 + 1] as f32, 0.060 * v, side * 0.5, human, 0.9972); }
    }
    /// One quaver of the song.
    pub(super) fn soar(&mut self) {
        let (h, heat, s, q) = (self.wing.high[0], self.heat[0], self.step, self.sixteenth()); let season = self.season[1]; if s == 0 { self.season[0] = season; } if s == 0 && self.bar % 8 == 0 && self.bar > 0 && self.wing.dark != (self.want == NIGHT) { self.wing.dark = !self.wing.dark; self.wing.drift = 7.0; }
        let b = self.bar % 32; let part = b / 8; let round = self.bar / 32; let dark = self.wing.dark; let c = self.chord(b); let n = |k: usize| c[k] as f32; let next = self.chord(b + 1); let far = lift(h, 0.45, 0.35); let human = 0.004 + self.r() * 0.012; let here = (b * 8 + s) as u16;
        self.ripple(c, s, q, 0.75 + 0.35 * far);
        // strings under the wings: a whole bar at a time, wider the higher it goes
        if s == 0 { for k in 1..5 { self.blow(Who::Viola, n(k), 0.044 + 0.040 * far, -0.5 + 0.2 * k as f32, 8.0 * q, 0.0, 0); } self.blow(Who::Cello, n(0), 0.090 + 0.030 * far, 0.2, 8.0 * q, 0.0, 0); self.blow(Who::Cello, if n(0) > 40.0 { n(0) - 5.0 } else { n(0) + 7.0 }, 0.050 + 0.035 * far, 0.35, 8.0 * q, 0.0, 0); }
        let bass = match s { 0 => Some(n(0)), 3 if heat > 0.3 => Some(n(0) + 12.0), 6 => Some(if next[0] > c[0] { next[0] as f32 - 2.0 } else { n(0) + 7.0 }), _ => None }; if let Some(m) = bass { self.add(Kind::Bass, m, if s == 0 { 0.17 } else { 0.10 }, 0.0, 2.6 * q, human); }
        // a pulse of three, three and two, that carries; the faster the flight the more of it
        let beat = lift(heat, [0.32, 0.12, 0.45, 0.40][season], 0.25); if beat > 0.02 && b % 16 != 15 { if matches!(s, 0 | 3 | 6) { self.add(Kind::Low, 0.0, 0.17 * beat * if s == 0 { 1.2 } else { 0.8 }, 0.0, 0.2, human); } self.add(if season == versions::WINTER { Kind::Bells } else { Kind::Shaker }, 60.0, 0.030 * beat * [1.0, 0.4, 0.6, 1.0, 0.4, 0.6, 1.0, 0.5][s], 0.4, 0.05, human); }
        if s == 0 && b % 8 == 0 { self.add(Kind::Brush, 60.0, 0.055, -0.3, 6.0 * q, 0.0); }
        // the horn answers from below while the melody holds its breath
        if far > 0.05 && (part >= 2 || b % 4 >= 2 || round % 2 == 1) { let line = match (s, b % 2) { (0, _) => Some((n(2), 4.0)), (4, 0) => Some((n(3), 4.0)), (4, _) => Some((n(4), 3.4)), _ => None }; if let Some((m, l)) = line { self.blow(Who::Horn, m - if m > 66.0 { 12.0 } else { 0.0 }, 0.105 * far, 0.35, l * q, human, 4); } }
        // the melody. By day the flute begins; by night the clarinet the town has just been listening to, an octave down, and the flute comes later
        if let Some(&(_, k, long)) = AIR.iter().find(|a| a.0 == here) {
            let m = self.tone(k as i32); let dur = long as f32 * q; let v = (0.116 + 0.022 * far) * (0.90 + 0.16 * self.r()) * if m > 88.0 { 0.80 } else { 1.0 }; let grace = long > 2 && self.r() < 0.38; let after = if grace { 0.075 } else { 0.0 }; let up = self.tone(k as i32 + 1);
            let lead: &[(Who, f32, f32, u8)] = match (dark, part, round % 2) { (false, 0, 0) | (false, 2, _) => &[(Who::Flute, 0.0, 1.0, 1)], (false, 0, _) => &[(Who::Oboe, 0.0, 0.85, 1)], (false, _, _) => &[(Who::Flute, 0.0, 1.0, 1), (Who::Oboe, -12.0, 0.42, 5)], (true, 0, _) => &[(Who::Clarinet, -12.0, 1.05, 5)], (true, 1, 0) | (true, 2, _) => &[(Who::Flute, 0.0, 0.92, 1)], (true, 1, _) => &[(Who::Oboe, 0.0, 0.75, 1)], (true, _, _) => &[(Who::Flute, 0.0, 0.80, 1), (Who::Clarinet, -12.0, 0.80, 5)] };
            // the season has a word in it: a fuller oboe in spring, a marimba in summer, violas in autumn, and in winter the music box, very high up
            match season { versions::SPRING if !dark => self.blow(Who::Oboe, m - 12.0, v * 0.30, 0.3, dur, human, 7), versions::SUMMER => { self.add(Kind::Marimba, m - 12.0, v * 0.55, 0.3, 0.9, human); if long > 2 { self.add(Kind::Marimba, m - 12.0, v * 0.30, 0.3, 0.7, human + q); } } versions::AUTUMN => self.blow(Who::Viola, (m - 12.0).min(76.0), v * 0.62, 0.25, dur, human, 7), versions::WINTER => { self.add(Kind::Celesta, m, v * 0.50, 0.25, 1.6, human); if long > 3 { self.add(Kind::Celesta, m + 12.0, v * 0.20, -0.3, 1.4, human + q); } } _ => {} }
            for &(who, oct, g, lane) in lead { let pan = if lane == 1 { 0.05 } else { -0.2 }; if grace && lane == 1 { self.blow(who, up + oct, v * g * 0.7, pan, 0.08, human, lane); } let w = if lane == 1 { after } else { 0.0 }; self.blow(who, m + oct, v * g, pan, dur - w - if long > 5 { 0.25 * q } else { 0.0 }, human + w, lane); }
        }
        // climbing and falling are heard: a flourish that goes the way the bird goes
        let lean = self.wing.lean[0]; if s >= 4 && (b % 4 == 3 || lean.abs() > 0.45 && b % 2 == 1) && lean.abs() > 0.15 { for j in 0..2 { let i = (s - 4) * 2 + j; let k = if lean > 0.0 { i } else { 7 - i }; self.blow(Who::Flute, n(k % 4 + 1) + if k > 3 { 24.0 } else { 12.0 }, 0.034 + 0.030 * lean.abs(), -0.4 + 0.1 * i as f32, 0.52 * q, human + j as f32 * 0.5 * q, 6); } }
        if far > 0.6 && b % 4 == 3 && s >= 5 { self.add(Kind::Vibes, n(s - 4) + 24.0, 0.030, 0.4, 1.8, human); }
        self.step += 1; if self.step == 8 { self.step = 0; self.bar += 1; }
    }
}
