// The round of the year: what the date does to leaves, weather, light and clothes. Everything follows from the clock, so that a date looks the same for everybody and one day passes softly into the next.
use crate::clock::{date, days, Clock};
use crate::world::hash;
use std::f32::consts::TAU;

pub const SPRING: usize = 0; pub const SUMMER: usize = 1; pub const AUTUMN: usize = 2; pub const WINTER: usize = 3;
/// As the command line and the texts have them.
pub const NAMES: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];
/// The day on which each of them is most itself: month and day. The planes are golden in the middle of November and bare before Christmas.
const BEST: [(i64, i64); 4] = [(4, 27), (7, 14), (11, 16), (12, 19)];

/// How leaves behave, one kind for each code that a tree carries in the fourth number of its tint. shader.wgsl knows the same codes.
pub const PLANE: u8 = 1; pub const NETTLE: u8 = 2; pub const TIPUANA: u8 = 3; pub const PAGODA: u8 = 4; pub const LIME: u8 = 5; pub const JACARANDA: u8 = 6; pub const POPLAR: u8 = 7; pub const EVER: u8 = 8; pub const ORANGE: u8 = 9; pub const FLOWERS: u8 = 10; pub const GRASS: u8 = 11;
pub fn kind(model: &str) -> u8 {
    const L: [(&str, u8); 25] = [("plane_tree", PLANE), ("nettle_tree", NETTLE), ("tipuana", TIPUANA), ("pagoda_tree", PAGODA), ("lime_tree", LIME), ("jacaranda", JACARANDA), ("poplar", POPLAR), ("orange_tree", ORANGE), ("palm", EVER), ("stone_pine", EVER), ("aleppo_pine", EVER), ("cypress", EVER), ("holm_oak", EVER), ("wood_oak", EVER), ("olive_tree", EVER), ("arbutus", EVER), ("hedge", EVER), ("ivy_wall", EVER), ("pittosporum", EVER), ("flower_bed", FLOWERS), ("oleander", FLOWERS), ("shrub", FLOWERS), ("wild_grass", GRASS), ("garrigue", GRASS), ("scrub", EVER)];
    L.iter().find(|l| model.starts_with(l.0)).map_or(0, |l| l.1)
}

/// 0 before `a`, 1 after `b`, soft between them.
fn ramp(n: f32, a: f32, b: f32) -> f32 { let k = ((n - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// Comes between `a` and `b`, goes between `c` and `d`: days of the year, where more than 365 is the next one.
fn span(n: f32, a: f32, b: f32, c: f32, d: f32) -> f32 { [n, n + 365.0].into_iter().map(|n| ramp(n, a, b) * (1.0 - ramp(n, c, d))).fold(0.0, f32::max) }

#[derive(Clone, Copy, Default)]
pub struct Year {
    /** how much of each season there is; together 1 */ pub part: [f32; 4],
    /** for each kind of leaf: how many hang, how far they have turned, how much is in flower, how young they are */ pub leaf: [[f32; 4]; 16],
    /** dry grass */ pub dry: f32, /** fallen leaves on the ground */ pub litter: f32, /** petals on the ground */ pub petals: f32, /** lights over the streets, from the end of November to the Three Kings */ pub lights: f32, /** haze of the hot months, mist of autumn */ pub haze: f32,
}
impl Year {
    pub fn at(c: &Clock) -> Year { let d = c.today(); let (y, _, _) = date(d); Year::on((d - days(y, 1, 1)) as f32 + c.hour() / 24.0) }
    /// `n`: days since the year began.
    pub fn on(n: f32) -> Year {
        let part = [span(n, 62.0, 82.0, 148.0, 168.0), span(n, 148.0, 168.0, 256.0, 276.0), span(n, 256.0, 276.0, 332.0, 350.0), span(n, 332.0, 350.0, 427.0, 447.0)]; let sum: f32 = part.iter().sum::<f32>().max(0.01);
        let mut leaf = [[1.0, 0.0, 0.0, 0.0]; 16]; let mut tree = |k: u8, out: [f32; 2], turn: [f32; 2], fall: [f32; 2], bloom: f32| { leaf[k as usize] = [span(n, out[0], out[1], fall[0], fall[1]), span(n, turn[0], turn[1], fall[1] + 12.0, fall[1] + 60.0), bloom, span(n, out[0], out[0] + 6.0, out[1] + 14.0, out[1] + 50.0)]; };
        tree(PLANE, [80.0, 106.0], [288.0, 324.0], [308.0, 352.0], 0.0); tree(NETTLE, [90.0, 112.0], [298.0, 330.0], [312.0, 344.0], 0.0); tree(PAGODA, [96.0, 122.0], [296.0, 328.0], [314.0, 346.0], span(n, 190.0, 205.0, 226.0, 242.0)); tree(LIME, [88.0, 110.0], [282.0, 312.0], [298.0, 334.0], span(n, 148.0, 158.0, 172.0, 184.0) * 0.5); tree(POPLAR, [82.0, 104.0], [292.0, 318.0], [306.0, 340.0], 0.0);
        // the two from South America keep their own calendar: they shed in spring, and flower when the others have long done so
        leaf[TIPUANA as usize] = [1.0 - 0.62 * span(n, 20.0, 95.0, 112.0, 140.0), 0.45 * span(n, 330.0, 365.0, 470.0, 485.0), span(n, 152.0, 166.0, 186.0, 205.0), span(n, 112.0, 130.0, 160.0, 190.0)]; leaf[JACARANDA as usize] = [1.0 - 0.94 * span(n, 40.0, 95.0, 160.0, 192.0), 0.5 * span(n, 345.0, 385.0, 470.0, 485.0), span(n, 140.0, 156.0, 186.0, 206.0), span(n, 160.0, 180.0, 210.0, 235.0)];
        leaf[EVER as usize] = [1.0, 0.10 * span(n, 170.0, 215.0, 262.0, 290.0), 0.0, 0.55 * span(n, 88.0, 112.0, 142.0, 172.0)]; leaf[ORANGE as usize] = [1.0, 0.0, span(n, 92.0, 106.0, 126.0, 140.0), 0.6 * span(n, 88.0, 112.0, 142.0, 172.0)];
        leaf[FLOWERS as usize] = [1.0 - 0.18 * span(n, 335.0, 360.0, 410.0, 440.0), 0.12 * span(n, 325.0, 350.0, 410.0, 430.0), 0.12 + 0.88 * span(n, 66.0, 105.0, 285.0, 325.0), span(n, 70.0, 95.0, 130.0, 165.0)]; leaf[GRASS as usize] = [1.0, span(n, 150.0, 182.0, 268.0, 318.0), span(n, 80.0, 105.0, 145.0, 170.0), span(n, 300.0, 345.0, 480.0, 520.0)];
        Year { part: part.map(|p| p / sum), leaf, dry: span(n, 158.0, 200.0, 258.0, 300.0), litter: span(n, 296.0, 326.0, 362.0, 402.0), petals: span(n, 146.0, 160.0, 194.0, 212.0), lights: span(n, 326.0, 327.5, 371.0, 372.0), haze: span(n, 172.0, 198.0, 236.0, 262.0) }
    }
    /// The season it is.
    pub fn now(&self) -> usize { (0..4).max_by(|a, b| self.part[*a].total_cmp(&self.part[*b])).unwrap_or(0) }
    /// Whether the trees of a kind are more bare than not.
    pub fn bare(&self, kind: u8) -> bool { self.leaf[(kind as usize).min(15)][0] < 0.35 }
}

/// Degrees in the shade: the averages of the Eixample, a day that is warmest at three, and a little chance.
pub fn average(c: &Clock) -> f32 { let d = c.today(); let n = (d - days(date(d).0, 1, 1)) as f32; 18.2 - 7.4 * (TAU * (n - 24.0) / 365.25).cos() }
pub fn degrees(c: &Clock, rain: f32) -> f32 { let d = c.today(); let n = (d - days(date(d).0, 1, 1)) as f32; let swing = hash(d as i32, 411) + hash(d as i32 - 1, 411) - 1.0; 18.2 - 7.4 * (TAU * (n - 24.0) / 365.25).cos() + 3.6 * (TAU * (c.hour() - 15.0) / 24.0).cos() + 2.6 * swing - 2.5 * rain }
/// The next time that a season is at its best, at the hour it is now.
pub fn best(c: &Clock, k: usize) -> f64 { let d = c.today(); let (y, _, _) = date(d); let (m, q) = BEST[k % 4]; let to = [y, y + 1].map(|y| days(y, m, q)).into_iter().find(|t| *t >= d).unwrap_or(d); crate::clock::at(to, c.hour()) }
/// What falls from the sky in the hours of `t`: 0 nothing, 1 rain, 2 a thunderstorm, 3 snow. The same for everybody. Spring has showers, summer a storm in the late afternoon, autumn whole wet days; winter is dry, and once in a while it snows.
pub fn sky(c: &Clock) -> u8 {
    let d = c.today(); let y = Year::at(c); let k = (c.hour() / 3.0) as i32; let day = hash(d as i32, 405); let block = hash(d as i32 * 8 + k, 404); let share = |a: [f32; 4]| -> f32 { (0..4).map(|i| y.part[i] * a[i]).sum() };
    if y.part[SUMMER] > 0.5 { return if day < 0.12 && (15..22).contains(&(c.hour() as i32)) && block < 0.7 { 2 } else { 0 }; }
    if day >= share([0.34, 0.12, 0.30, 0.17]) || block >= share([0.42, 0.7, 0.78, 0.55]) { return 0; } if y.part[WINTER] > 0.8 && hash(d as i32, 407) < 0.22 { 3 } else { 1 }
}

#[cfg(test)] mod tests {
    use super::*;
    fn on(m: i64, d: i64) -> Year { Year::on((days(2026, m, d) - days(2026, 1, 1)) as f32) }
    #[test] fn the_trees_keep_the_calendar() {
        let left = |m, d, k: u8| on(m, d).leaf[k as usize][0]; for k in [PLANE, NETTLE, PAGODA, LIME, POPLAR] { assert!(left(1, 20, k) < 0.02 && left(7, 15, k) > 0.98, "kind {k}"); assert!(on(11, 14).leaf[k as usize][1] > 0.6 && on(7, 15).leaf[k as usize][1] < 0.01, "kind {k}"); }
        for n in 0..365 { let y = Year::on(n as f32); assert!(y.leaf[EVER as usize][0] == 1.0 && y.leaf[ORANGE as usize][0] == 1.0); assert!((y.part.iter().sum::<f32>() - 1.0).abs() < 1e-3); // nothing jumps from one day to the next, not even at New Year
            let z = Year::on((n + 1) as f32 % 365.0); for (a, b) in y.leaf.iter().flatten().chain(&y.part).zip(z.leaf.iter().flatten().chain(&z.part)) { assert!((a - b).abs() < 0.36, "day {n}: {a} to {b}"); } }
        for (k, (m, d)) in BEST.into_iter().enumerate() { assert_eq!(on(m, d).now(), k); }
    }
    #[test] fn snow_keeps_to_winter_and_storms_to_summer() {
        let mut n = [[0; 4]; 4]; for d in days(2020, 1, 1)..days(2030, 1, 1) { for h in [1.0, 4.0, 7.0, 10.0, 13.0, 16.0, 19.0, 22.0] { let c = Clock { t: crate::clock::at(d, h) }; n[Year::at(&c).now()][sky(&c) as usize] += 1; } }
        assert!(n[WINTER][3] > 0 && n[SPRING][3] + n[SUMMER][3] + n[AUTUMN][3] == 0, "{n:?}"); assert!(n[SUMMER][2] > 0 && n[SPRING][2] + n[AUTUMN][2] + n[WINTER][2] == 0, "{n:?}"); assert!(n[AUTUMN][1] > n[SUMMER][1] + n[SUMMER][2], "{n:?}");
    }
}
