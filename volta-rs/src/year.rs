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
pub const ROBINIA: u8 = 12; pub const KOELREUTERIA: u8 = 13; pub const MELIA: u8 = 14; pub const ELM: u8 = 15; pub const PRIVET: u8 = 16; pub const JUDAS: u8 = 17; pub const PLUM: u8 = 18; pub const ALMOND: u8 = 19; pub const PEAR: u8 = 20; pub const CRAPE: u8 = 21; pub const GINKGO: u8 = 22; pub const MAGNOLIA: u8 = 23; pub const MIMOSA: u8 = 24; pub const SILK: u8 = 25; pub const GREVILLEA: u8 = 26;
/// Shrubs and flowers: LONG flowers from May to November, SPRING in April and May, COLD through the winter; the three BEDs follow each other in the same soil.
pub const LONG: u8 = 27; pub const SPRINGING: u8 = 28; pub const COLD: u8 = 29; pub const ROSE: u8 = 30; pub const LAVENDER: u8 = 31; pub const CREEPER: u8 = 32; pub const WISTERIA: u8 = 33; pub const WINTER_BED: u8 = 34; pub const SPRING_BED: u8 = 35; pub const SUMMER_BED: u8 = 36; pub const MEADOW: u8 = 37; pub const PHOTINIA: u8 = 38; pub const PLUMES: u8 = 39;
/// The reddest of the autumn, and the trees with red flowers in summer.
pub const SWEETGUM: u8 = 40; pub const CORAL: u8 = 41;
/// Places for kinds in the tables of the shader.
pub const KINDS: usize = 48;
pub fn kind(model: &str) -> u8 {
    const L: [(&str, u8); 89] = [("mulberry", ELM), ("maple", ELM), ("ash", ELM), ("fig_tree", ELM), ("weeping_willow", ELM), ("honey_locust", GINKGO), ("horse_chestnut", ROBINIA), ("catalpa", ROBINIA), ("sweetgum", SWEETGUM), ("coral_tree", CORAL), ("pomegranate", CORAL), ("carob", EVER), ("laurel", EVER), ("casuarina", EVER), ("ombu", EVER), ("cedar", EVER), ("loquat", EVER), ("lagunaria", EVER), ("robinia", ROBINIA), ("koelreuteria", KOELREUTERIA), ("albizia", KOELREUTERIA), ("melia", MELIA), ("elm", ELM), ("box_elder", ELM), ("privet_tree", PRIVET), ("judas_tree", JUDAS), ("tamarisk", JUDAS), ("cherry_plum", PLUM), ("almond", ALMOND), ("pear_tree", PEAR), ("crape_myrtle", CRAPE), ("ginkgo", GINKGO), ("magnolia", MAGNOLIA), ("mimosa", MIMOSA), ("silk_floss", SILK), ("grevillea", GREVILLEA), ("bottle_tree", EVER), ("rubber_tree", EVER), ("eucalyptus", EVER), ("pepper_tree", EVER), ("canary_palm", EVER), ("small_palm", SPRINGING),
        ("rose_bush", ROSE), ("lavender", LAVENDER), ("agapanthus", LAVENDER), ("rosemary", COLD), ("strelitzia", COLD), ("cactus/3", COLD), ("cactus", EVER), ("hibiscus", LONG), ("lantana", LONG), ("plumbago", LONG), ("bougainvillea/2", WISTERIA), ("bougainvillea/3", CREEPER), ("bougainvillea/4", SPRINGING), ("bougainvillea", LONG), ("cistus", SPRINGING), ("broom", SPRINGING), ("photinia", PHOTINIA), ("grasses", PLUMES), ("bedding/0", WINTER_BED), ("bedding/1", WINTER_BED), ("bedding", SPRING_BED), ("wildflowers", MEADOW),
        ("plane_tree", PLANE), ("nettle_tree", NETTLE), ("tipuana", TIPUANA), ("pagoda_tree", PAGODA), ("lime_tree", LIME), ("jacaranda", JACARANDA), ("poplar", POPLAR), ("orange_tree", ORANGE), ("palm", EVER), ("stone_pine", EVER), ("aleppo_pine", EVER), ("cypress", EVER), ("holm_oak", EVER), ("wood_oak", EVER), ("olive_tree", EVER), ("arbutus", EVER), ("hedge", EVER), ("ivy_wall", EVER), ("pittosporum", EVER), ("flower_bed", SUMMER_BED), ("oleander", FLOWERS), ("shrub", FLOWERS), ("wild_grass", GRASS), ("garrigue", GRASS), ("scrub", EVER)];
    L.iter().find(|l| model.starts_with(l.0)).map_or(0, |l| l.1)
}
/// The kind of a model with how the wind takes it, as its tint carries them: 64 more for stiff leaves, 192 for long thin ones that are never still.
pub fn wears(model: &str) -> u8 {
    const STIFF: [&str; 19] = ["laurel", "carob", "ombu", "loquat", "lagunaria", "magnolia", "rubber_tree", "holm_oak", "wood_oak", "hedge", "pittosporum", "photinia", "strelitzia", "small_palm", "privet_tree", "orange_tree", "rosemary", "cactus", "cypress"]; const LOOSE: [&str; 20] = ["casuarina", "weeping_willow", "honey_locust", "ash", "poplar", "eucalyptus", "pepper_tree", "grasses", "wild_grass", "wildflowers", "robinia", "ginkgo", "melia", "tamarisk", "albizia", "mimosa", "lavender", "broom", "elm", "agapanthus"];
    let k = kind(model); let is = |l: &[&str]| l.iter().any(|n| model.starts_with(n)); if k == 0 { 0 } else if is(&STIFF) { k | 64 } else if is(&LOOSE) { k | 192 } else { k }
}

/// 0 before `a`, 1 after `b`, soft between them.
fn ramp(n: f32, a: f32, b: f32) -> f32 { let k = ((n - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// Comes between `a` and `b`, goes between `c` and `d`: days of the year, where more than 365 is the next one.
fn span(n: f32, a: f32, b: f32, c: f32, d: f32) -> f32 { [n, n + 365.0].into_iter().map(|n| ramp(n, a, b) * (1.0 - ramp(n, c, d))).fold(0.0, f32::max) }

#[derive(Clone, Copy)]
pub struct Year {
    /** how much of each season there is; together 1 */ pub part: [f32; 4],
    /** for each kind of leaf: how many hang, how far they have turned, how much is in flower, how young they are */ pub leaf: [[f32; 4]; KINDS],
    /** dry grass */ pub dry: f32, /** fallen leaves on the ground */ pub litter: f32, /** petals on the ground */ pub petals: f32, /** lights over the streets, from the end of November to the Three Kings */ pub lights: f32, /** haze of the hot months, mist of autumn */ pub haze: f32,
}
impl Default for Year { fn default() -> Year { Year::on(0.0) } }
impl Year {
    pub fn at(c: &Clock) -> Year { let d = c.today(); let (y, _, _) = date(d); Year::on((d - days(y, 1, 1)) as f32 + c.hour() / 24.0) }
    /// `n`: days since the year began.
    pub fn on(n: f32) -> Year {
        let part = [span(n, 62.0, 82.0, 148.0, 168.0), span(n, 148.0, 168.0, 256.0, 276.0), span(n, 256.0, 276.0, 332.0, 350.0), span(n, 332.0, 350.0, 427.0, 447.0)]; let sum: f32 = part.iter().sum::<f32>().max(0.01);
        let mut leaf = [[1.0, 0.0, 0.0, 0.0]; KINDS]; let mut tree = |k: u8, out: [f32; 2], turn: [f32; 2], fall: [f32; 2], bloom: f32| { leaf[k as usize] = [span(n, out[0], out[1], fall[0], fall[1]), span(n, turn[0], turn[1], fall[1] + 12.0, fall[1] + 60.0), bloom, span(n, out[0], out[0] + 6.0, out[1] + 14.0, out[1] + 50.0)]; };
        tree(PLANE, [80.0, 106.0], [288.0, 324.0], [308.0, 352.0], 0.0); tree(NETTLE, [90.0, 112.0], [298.0, 330.0], [312.0, 344.0], 0.0); tree(PAGODA, [96.0, 122.0], [296.0, 328.0], [314.0, 346.0], span(n, 190.0, 205.0, 226.0, 242.0)); tree(LIME, [88.0, 110.0], [282.0, 312.0], [298.0, 334.0], span(n, 148.0, 158.0, 172.0, 184.0) * 0.5); tree(POPLAR, [82.0, 104.0], [292.0, 318.0], [306.0, 340.0], 0.0);
        // those that flower on bare wood, one after the other from January to April: almond, plum, pear, Judas tree
        let at = |a: f32, b: f32, c: f32, d: f32| span(n, a, b, c, d); tree(ALMOND, [62.0, 84.0], [292.0, 318.0], [298.0, 332.0], at(26.0, 36.0, 54.0, 68.0)); tree(PLUM, [72.0, 92.0], [304.0, 328.0], [318.0, 346.0], at(50.0, 60.0, 76.0, 88.0)); tree(PEAR, [82.0, 100.0], [310.0, 336.0], [332.0, 362.0], at(66.0, 76.0, 90.0, 102.0)); tree(JUDAS, [104.0, 126.0], [290.0, 318.0], [306.0, 340.0], at(80.0, 92.0, 112.0, 126.0));
        tree(ROBINIA, [90.0, 112.0], [286.0, 316.0], [298.0, 336.0], at(114.0, 123.0, 134.0, 146.0)); tree(KOELREUTERIA, [86.0, 110.0], [280.0, 312.0], [302.0, 340.0], at(154.0, 166.0, 188.0, 204.0)); tree(MELIA, [92.0, 116.0], [290.0, 318.0], [304.0, 336.0], at(112.0, 124.0, 142.0, 156.0)); tree(ELM, [72.0, 94.0], [298.0, 328.0], [314.0, 348.0], 0.0); tree(CRAPE, [98.0, 122.0], [282.0, 308.0], [304.0, 336.0], at(184.0, 200.0, 250.0, 274.0)); tree(SWEETGUM, [86.0, 108.0], [288.0, 318.0], [318.0, 350.0], 0.0); tree(CORAL, [92.0, 116.0], [300.0, 326.0], [314.0, 346.0], at(126.0, 142.0, 190.0, 216.0)); tree(GINKGO, [92.0, 114.0], [298.0, 316.0], [322.0, 344.0], 0.0);
        tree(CREEPER, [86.0, 108.0], [266.0, 292.0], [302.0, 332.0], 0.0); tree(WISTERIA, [98.0, 122.0], [292.0, 318.0], [304.0, 336.0], at(86.0, 96.0, 114.0, 128.0)); leaf[SILK as usize] = [1.0 - 0.8 * at(300.0, 350.0, 462.0, 492.0), 0.5 * at(290.0, 330.0, 462.0, 480.0), at(248.0, 264.0, 300.0, 322.0), at(100.0, 122.0, 150.0, 180.0)];
        // the two from South America keep their own calendar: they shed in spring, and flower when the others have long done so
        leaf[TIPUANA as usize] = [1.0 - 0.62 * span(n, 20.0, 95.0, 112.0, 140.0), 0.45 * span(n, 330.0, 365.0, 470.0, 485.0), span(n, 152.0, 166.0, 186.0, 205.0), span(n, 112.0, 130.0, 160.0, 190.0)]; leaf[JACARANDA as usize] = [1.0 - 0.94 * span(n, 40.0, 95.0, 160.0, 192.0), 0.5 * span(n, 345.0, 385.0, 470.0, 485.0), span(n, 140.0, 156.0, 186.0, 206.0), span(n, 160.0, 180.0, 210.0, 235.0)];
        leaf[EVER as usize] = [1.0, 0.10 * span(n, 170.0, 215.0, 262.0, 290.0), 0.0, 0.55 * span(n, 88.0, 112.0, 142.0, 172.0)]; leaf[ORANGE as usize] = [1.0, 0.0, span(n, 92.0, 106.0, 126.0, 140.0), 0.6 * span(n, 88.0, 112.0, 142.0, 172.0)];
        leaf[FLOWERS as usize] = [1.0 - 0.18 * span(n, 335.0, 360.0, 410.0, 440.0), 0.12 * span(n, 325.0, 350.0, 410.0, 430.0), 0.12 + 0.88 * span(n, 66.0, 105.0, 285.0, 325.0), span(n, 70.0, 95.0, 130.0, 165.0)]; leaf[GRASS as usize] = [1.0, span(n, 150.0, 182.0, 268.0, 318.0), span(n, 80.0, 105.0, 145.0, 170.0), span(n, 300.0, 345.0, 480.0, 520.0)];
        // those that keep their leaves
        let young = 0.5 * at(88.0, 112.0, 142.0, 172.0); let mut keeps = |k: u8, least: f32, bloom: f32| leaf[k as usize] = [1.0 - (1.0 - least) * at(335.0, 360.0, 415.0, 445.0), 0.0, bloom, young];
        keeps(PRIVET, 1.0, at(154.0, 164.0, 182.0, 196.0)); keeps(MAGNOLIA, 1.0, at(138.0, 154.0, 190.0, 214.0)); keeps(MIMOSA, 1.0, at(16.0, 30.0, 56.0, 72.0)); keeps(GREVILLEA, 1.0, at(116.0, 128.0, 158.0, 174.0)); keeps(LONG, 0.72, at(122.0, 150.0, 300.0, 338.0)); keeps(SPRINGING, 1.0, at(90.0, 108.0, 150.0, 172.0)); keeps(COLD, 1.0, at(296.0, 330.0, 455.0, 482.0)); keeps(ROSE, 0.5, at(104.0, 122.0, 168.0, 190.0).max(0.7 * at(248.0, 264.0, 308.0, 332.0)).max(0.16 * at(160.0, 170.0, 262.0, 272.0))); keeps(LAVENDER, 1.0, at(146.0, 160.0, 198.0, 220.0));
        leaf[PHOTINIA as usize] = [1.0, 0.0, 0.0, at(66.0, 82.0, 116.0, 148.0)]; leaf[PLUMES as usize] = [1.0, 0.85 * at(296.0, 345.0, 425.0, 452.0), 1.0, 0.0]; for (k, a) in [(WINTER_BED, at(302.0, 312.0, 437.0, 447.0)), (SPRING_BED, at(72.0, 82.0, 126.0, 136.0)), (SUMMER_BED, at(126.0, 136.0, 302.0, 312.0))] { leaf[k as usize] = [a, 0.0, a, 0.0]; } leaf[MEADOW as usize] = [at(18.0, 48.0, 160.0, 188.0), 0.6 * at(140.0, 162.0, 190.0, 210.0), at(60.0, 82.0, 148.0, 170.0), 0.0];
        Year { part: part.map(|p| p / sum), leaf, dry: span(n, 158.0, 200.0, 258.0, 300.0), litter: span(n, 296.0, 326.0, 362.0, 402.0), petals: span(n, 32.0, 42.0, 300.0, 322.0), lights: span(n, 325.4, 325.9, 371.06, 371.10), haze: span(n, 172.0, 198.0, 236.0, 262.0) }
    }
    /// The season it is.
    pub fn now(&self) -> usize { (0..4).max_by(|a, b| self.part[*a].total_cmp(&self.part[*b])).unwrap_or(0) }
    /// Whether the trees of a kind are more bare than not.
    pub fn bare(&self, kind: u8) -> bool { self.leaf[(kind as usize).min(KINDS - 1)][0] < 0.35 }
}

/// Degrees in the shade: the averages of the Eixample, a day that is warmest at three, and a little chance.
pub fn average(c: &Clock) -> f32 { let d = c.today(); let n = (d - days(date(d).0, 1, 1)) as f32; 18.2 - 7.4 * (TAU * (n - 24.0) / 365.25).cos() }
pub fn degrees(c: &Clock, rain: f32) -> f32 { let d = c.today(); let n = (d - days(date(d).0, 1, 1)) as f32; let swing = hash(d as i32, 411) + hash(d as i32 - 1, 411) - 1.0; 18.2 - 7.4 * (TAU * (n - 24.0) / 365.25).cos() + 3.6 * (TAU * (c.hour() - 15.0) / 24.0).cos() + 2.6 * swing - 2.5 * rain - if snow_day(d) { 9.0 } else { 0.0 } }
/// The next time that a season is at its best, at the hour it is now.
pub fn best(c: &Clock, k: usize) -> f64 { let d = c.today(); let (y, _, _) = date(d); let (m, q) = BEST[k % 4]; let to = [y, y + 1].map(|y| days(y, m, q)).into_iter().find(|t| *t >= d).unwrap_or(d); crate::clock::at(to, c.hour()) }
/// What falls from the sky at a moment: 0 nothing, 1 rain, 2 a thunderstorm, 3 snow. storm.rs says when; on one day in a few winters it is snow.
pub fn sky(c: &Clock) -> u8 { let f = crate::game::storm::forecast(c.t); if f.rain <= 0.0 { 0 } else if snow_day(c.today()) { 3 } else if f.storm > 0.0 { 2 } else { 1 } }
/// Snow lies in the streets of Barcelona once in a few years, and then for a day: each winter has one day on which it might, and two winters in three let it pass.
pub fn snow_day(day: i64) -> bool { let (y, m, _) = date(day); let y = if m > 6 { y + 1 } else { y }; hash(y as i32, 419) < 0.34 && day == days(y, 1, 1) + (hash(y as i32, 421) * 64.0) as i64 - 8 }

#[cfg(test)] mod tests {
    use super::*;
    fn on(m: i64, d: i64) -> Year { Year::on((days(2026, m, d) - days(2026, 1, 1)) as f32) }
    #[test] fn the_trees_keep_the_calendar() {
        let left = |m, d, k: u8| on(m, d).leaf[k as usize][0]; for k in [PLANE, NETTLE, PAGODA, LIME, POPLAR, ROBINIA, MELIA, ELM, GINKGO, JUDAS, ALMOND] { assert!(left(1, 20, k) < 0.02 && left(7, 15, k) > 0.98, "kind {k}"); assert!(on(11, 14).leaf[k as usize][1] > 0.6 && on(7, 15).leaf[k as usize][1] < 0.01, "kind {k}"); }
        let out = |m, d, k: u8| on(m, d).leaf[k as usize][2]; for (k, m, d) in [(ALMOND, 2, 12), (PLUM, 3, 10), (PEAR, 3, 24), (JUDAS, 4, 12)] { assert!(out(m, d, k) > 0.9 && left(m, 1, k) < 0.5 && out(7, 15, k) < 0.01, "kind {k}"); } for n in 0..365 { let y = Year::on(n as f32); let beds = [WINTER_BED, SPRING_BED, SUMMER_BED].map(|k| y.leaf[k as usize][0]); assert!((0.9..1.1).contains(&beds.iter().sum::<f32>()), "day {n}: {beds:?}"); }
        for n in 0..365 { let y = Year::on(n as f32); assert!(y.leaf[EVER as usize][0] == 1.0 && y.leaf[ORANGE as usize][0] == 1.0); assert!((y.part.iter().sum::<f32>() - 1.0).abs() < 1e-3); // nothing jumps from one day to the next, not even at New Year
            let z = Year::on((n + 1) as f32 % 365.0); for (a, b) in y.leaf.iter().flatten().chain(&y.part).zip(z.leaf.iter().flatten().chain(&z.part)) { assert!((a - b).abs() < 0.36, "day {n}: {a} to {b}"); } }
        for (k, (m, d)) in BEST.into_iter().enumerate() { assert_eq!(on(m, d).now(), k); }
    }
    #[test] fn snow_keeps_to_winter_and_storms_like_it_hot() {
        let mut n = [[0; 4]; 4]; for d in days(2020, 1, 1)..days(2050, 1, 1) { for h in [1.0, 4.0, 7.0, 10.0, 13.0, 16.0, 19.0, 22.0] { let c = Clock { t: crate::clock::at(d, h) }; n[Year::at(&c).now()][sky(&c) as usize] += 1; } }
        let white = (days(2020, 7, 1)..days(2050, 7, 1)).filter(|d| snow_day(*d)).count(); assert!((5..16).contains(&white), "{white} days of snow in thirty years"); assert!(n[WINTER][3] > 0 && n[SPRING][3] + n[SUMMER][3] + n[AUTUMN][3] == 0, "{n:?}"); let share = |k: usize| n[k][2] as f32 / (n[k][1] + n[k][2]) as f32; assert!([SPRING, AUTUMN, WINTER].iter().all(|k| share(SUMMER) > share(*k)), "{n:?}"); assert!(n[AUTUMN][1] + n[AUTUMN][2] > n[SUMMER][1] + n[SUMMER][2], "{n:?}");
    }
}
