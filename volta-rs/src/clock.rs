// The one clock of the city: the date and hour of Barcelona. Light, trains, shops and people all follow it. After src/transit/clock.js.
use std::f64::consts::{PI, TAU};

/// Days since 1970 of a date, and back.
pub fn days(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let e = y.div_euclid(400); let yo = y - e * 400; let dy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1; e * 146097 + yo * 365 + yo / 4 - yo / 100 + dy - 719468 }
pub fn date(z: i64) -> (i64, i64, i64) { let z = z + 719468; let e = z.div_euclid(146097); let o = z - e * 146097; let y = (o - o / 1460 + o / 36524 - o / 146096) / 365; let dy = o - (365 * y + y / 4 - y / 100); let m = (5 * dy + 2) / 153; let d = dy - (153 * m + 2) / 5 + 1; let m = if m < 10 { m + 3 } else { m - 9 }; (y + e * 400 + (m <= 2) as i64, m, d) }
/// 0 Sunday to 6 Saturday.
pub fn weekday(day: i64) -> i64 { (day + 4).rem_euclid(7) }
fn last_sunday(y: i64, m: i64) -> i64 { let d = days(y, m, 31); d - weekday(d) }
/// Seconds Barcelona is ahead of UTC.
fn ahead(t: f64) -> f64 { let y = date((t / 86400.0).floor() as i64).0; let h = 3600.0; let (a, b) = (last_sunday(y, 3) as f64 * 86400.0 + h, last_sunday(y, 10) as f64 * 86400.0 + h); if t >= a && t < b { 7200.0 } else { 3600.0 } }
/// The moment from which the seconds of a timetable's day count: twelve hours before its noon.
pub fn midnight(day: i64) -> f64 { let n = day as f64 * 86400.0 + 43200.0; n - ahead(n - 3600.0) - 43200.0 }

pub const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const LAT: f64 = 41.387 * PI / 180.0; const LON: f64 = 2.17;

/// `t`: seconds since 1970, moved from the real ones as the player likes.
#[derive(Clone, Copy)] pub struct Clock { pub t: f64 }
impl Clock {
    pub fn real() -> Clock { Clock { t: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) } }
    fn local(&self) -> f64 { self.t + ahead(self.t) }
    pub fn today(&self) -> i64 { (self.local() / 86400.0).floor() as i64 }
    pub fn hour(&self) -> f32 { (self.local().rem_euclid(86400.0) / 3600.0) as f32 }
    /// The day a timetable or a night out counts to: it ends at four in the morning.
    pub fn service(&self) -> i64 { ((self.local() - 14400.0) / 86400.0).floor() as i64 }
    pub fn weekday(&self) -> i64 { weekday(self.service()) }
    pub fn hour_of(&self, t: f64) -> String { hm(t) }
    pub fn text(&self) -> String { hm(self.t) }
    pub fn date(&self) -> String { let d = self.today(); let (_, m, q) = date(d); crate::t!("{0} {1} {2}", crate::lang::tr(DAYS[weekday(d) as usize]), q, crate::lang::tr(MONTHS[m as usize - 1])) }
    /// What is celebrated today, or nothing.
    pub fn feast(&self) -> &'static str { feast(self.today()).0 }
    /// The next time it is `h` o'clock.
    pub fn next(&self, h: f32) -> f64 { let mut d = self.today(); loop { let t = at(d, h); if t > self.t + 60.0 { return t; } d += 1; } }
    /// Compass bearing and height of the sun, in degrees.
    pub fn sun(&self) -> (f32, f32) { let (dec, eot) = dial(self.t); let h = (((self.t / 60.0).rem_euclid(1440.0) + eot + LON * 4.0) / 4.0 - 180.0) * PI / 180.0; let el = (LAT.sin() * dec.sin() + LAT.cos() * dec.cos() * h.cos()).asin(); let az = (-dec.cos() * h.sin()).atan2(dec.sin() * LAT.cos() - dec.cos() * LAT.sin() * h.cos()); ((az * 180.0 / PI).rem_euclid(360.0) as f32, (el * 180.0 / PI) as f32) }
    /// Which way the moon is, and which way the sun that lights it: east, up and south, as the game has them. Good to half a degree, which is the moon itself.
    pub fn moon(&self) -> [[f32; 3]; 2] {
        let d = self.t / 86400.0 - 10957.5; let r = |a: f64| a.to_radians(); let (l, m, f) = (218.316 + 13.176396 * d, r(134.963 + 13.064993 * d), r(93.272 + 13.229350 * d)); let (lon, lat, eps) = (r(l + 6.289 * m.sin()), r(5.128 * f.sin()), r(23.439)); let ra = (lon.sin() * eps.cos() - lat.tan() * eps.sin()).atan2(lon.cos()); let dec = (lat.sin() * eps.cos() + lat.cos() * eps.sin() * lon.sin()).asin();
        let h = r(280.46061837 + 360.98564736629 * d + LON) - ra; let el = (LAT.sin() * dec.sin() + LAT.cos() * dec.cos() * h.cos()).asin(); let az = (-dec.cos() * h.sin()).atan2(dec.sin() * LAT.cos() - dec.cos() * LAT.sin() * h.cos()); let way = |az: f64, el: f64| [(az.sin() * el.cos()) as f32, el.sin() as f32, (-az.cos() * el.cos()) as f32]; let (a, e) = self.sun(); [way(az, el), way((a as f64).to_radians(), (e as f64).to_radians())]
    }
    /// The hour of the day at which the sun goes down.
    pub fn sunset(&self) -> f32 { let u = self.today() as f64 * 86400.0 + 43200.0; let (dec, eot) = dial(u); let h = ((-0.01454 - LAT.sin() * dec.sin()) / (LAT.cos() * dec.cos())).acos() * 180.0 / PI / 15.0; (12.0 - eot / 60.0 - LON / 15.0 + ahead(u) / 3600.0 + h) as f32 }
}
/// `h` o'clock on a day.
pub fn at(day: i64, h: f32) -> f64 { midnight(day) + h as f64 * 3600.0 }
pub fn hm(t: f64) -> String { let m = ((t + ahead(t)) / 60.0 + 1e-6).floor() as i64; format!("{:02}:{:02}", m.div_euclid(60).rem_euclid(24), m.rem_euclid(60)) }
fn dial(t: f64) -> (f64, f64) { let y = date((t / 86400.0).floor() as i64).0; let n = t / 86400.0 - days(y, 1, 1) as f64 + 1.0; let g = TAU * (n - 81.0) / 364.0; (0.4093 * (TAU * (n - 81.0) / 365.25).sin(), 9.87 * (2.0 * g).sin() - 7.53 * g.cos() - 1.5 * g.sin()) }

/// Easter Sunday of a year, after Butcher.
fn easter(y: i64) -> i64 { let (a, b, c) = (y % 19, y / 100, y % 100); let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30; let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7; let m = (a + 11 * h + 22 * l) / 451; let n = h + l - 7 * m + 114; days(y, n / 31, n % 31 + 1) }
/// The name of the day in Barcelona's calendar, and whether shops and offices stay shut.
pub fn feast(day: i64) -> (&'static str, bool) {
    let (y, m, d) = date(day); match (m, d) { (1, 1) => return ("New Year’s Day", true), (1, 5) => return ("Eve of the Three Kings", false), (1, 6) => return ("The Three Kings", true), (4, 23) => return ("Sant Jordi", false), (5, 1) => return ("Labour Day", true), (6, 23) => return ("Eve of Sant Joan", false), (6, 24) => return ("Sant Joan", true), (8, 15) => return ("The Assumption", true), (8, 16..=21) => return ("Festa Major de Gràcia", false), (9, 11) => return ("National Day of Catalonia", true), (9, 24) => return ("La Mercè", true), (9, 23 | 25 | 26) => return ("Festes de la Mercè", false), (10, 12) => return ("Hispanic Day", true), (11, 1) => return ("All Saints", true), (12, 6) => return ("Constitution Day", true), (12, 8) => return ("The Immaculate Conception", true), (12, 24) => return ("Christmas Eve", false), (12, 25) => return ("Christmas", true), (12, 26) => return ("Sant Esteve", true), (12, 31) => return ("New Year’s Eve", false), _ => {} }
    match day - easter(y) { -2 => ("Good Friday", true), 1 => ("Easter Monday", true), 50 => ("Whit Monday", true), _ => ("", false) }
}
/// The day of the week as people live it: a public holiday is a Sunday.
pub fn lived(day: i64) -> i64 { if feast(day).1 { 0 } else { weekday(day) } }
/// Whether nobody has to get up the next morning.
pub fn late(day: i64) -> bool { matches!(lived(day + 1), 0 | 6) && !matches!(date(day), (_, 12, 24 | 25)) || matches!(date(day), (_, 12, 31) | (_, 6, 23)) }

/// What the week has in store, from src/people/week.js.
#[derive(Clone, Copy, Default)]
pub struct Week { pub day: i64, pub date: i64, pub h: f32, pub party: bool, pub playing: bool, pub violin: bool, pub visit: bool, pub morning: bool, pub sardana: bool, pub shops: f32, pub people: f32, pub cars: f32, pub tables: i32, pub free: bool }
/// How full the roads and the pavements are, hour by hour. A day lasts until four: its first four hours are the night after it.
const CARS: [[f32; 24]; 3] = [
    [0.15, 0.10, 0.07, 0.05, 0.06, 0.16, 0.46, 0.95, 1.15, 1.02, 0.86, 0.84, 0.88, 0.97, 1.00, 0.92, 0.96, 1.10, 1.18, 1.05, 0.80, 0.54, 0.36, 0.24], // a working day: to work, for lunch and home
    [0.40, 0.33, 0.27, 0.20, 0.10, 0.09, 0.15, 0.26, 0.42, 0.58, 0.72, 0.82, 0.86, 0.80, 0.64, 0.60, 0.68, 0.80, 0.86, 0.84, 0.74, 0.60, 0.52, 0.46], // Saturday: late, and all night
    [0.14, 0.09, 0.06, 0.05, 0.08, 0.07, 0.08, 0.13, 0.22, 0.36, 0.50, 0.62, 0.68, 0.60, 0.46, 0.44, 0.54, 0.70, 0.86, 0.92, 0.78, 0.52, 0.32, 0.20], // Sunday and holidays: a slow morning, and everybody back in the evening
];
const WALKS: [[f32; 24]; 3] = [
    [0.18, 0.10, 0.06, 0.04, 0.04, 0.08, 0.20, 0.52, 0.90, 0.80, 0.74, 0.82, 0.92, 1.00, 0.95, 0.80, 0.88, 1.04, 1.12, 1.10, 0.98, 0.74, 0.48, 0.30],
    [0.85, 0.70, 0.52, 0.28, 0.10, 0.06, 0.08, 0.18, 0.38, 0.62, 0.85, 1.05, 1.15, 1.08, 0.90, 0.82, 0.95, 1.12, 1.22, 1.20, 1.10, 1.00, 1.00, 0.95],
    [0.18, 0.10, 0.06, 0.04, 0.05, 0.05, 0.07, 0.14, 0.30, 0.52, 0.80, 1.02, 1.12, 1.05, 0.85, 0.72, 0.85, 1.05, 1.12, 1.02, 0.80, 0.55, 0.35, 0.24],
];
pub fn week(c: &Clock, wet: bool) -> Week {
    let (now, h) = (c.service(), c.hour()); let day = lived(now); let free = day == 0 || day == 6; let eve = late(now); let party = eve && !(4.0..21.0).contains(&h); let open = h >= 8.0 || h < if party { 2.5 } else { 1.0 }; let (_, m, d) = date(now);
    let shops = if day == 0 { if (9.0..15.0).contains(&h) { 0.25 } else { 0.08 } } else if (10.0..20.5).contains(&h) { if day == 6 && h > 14.0 { 0.7 } else { 0.95 } } else if (8.0..22.0).contains(&h) { 0.45 } else { 0.06 };
    let kind = match day { 6 => 1, 0 => 2, _ => 0 }; let hour = |q: &[[f32; 24]; 3]| { let at = |i: usize| { let k = if eve && !(4..22).contains(&i) { 1 } else { kind }; q[k][i] }; let i = h as usize % 24; if i == 3 { return at(3); } at(i) + (at((i + 1) % 24) - at(i)) * h.fract() };
    // the year: half the town is away in August, and hardly anybody drives on Christmas Day; the last evenings are spent at table
    let mut cars = hour(&CARS) * match (m, d) { (12, 25) | (1, 1) => 0.55, (8, 8..=22) => 0.6, (8, _) => 0.72, (12, 26) => 0.8, _ => 1.0 }; let mut people = hour(&WALKS) * match (m, d) { (12, 25) => 0.55, (8, _) => 0.85, (4, 23) => 1.35, _ if feast(now).0.is_empty() => 1.0, _ => 1.15 }; if m == 12 && d == 24 && !(4.0..20.0).contains(&h) { cars *= 0.35; people *= 0.3; } if m == 12 && d == 31 && (20.5..23.9).contains(&h) { cars *= 0.55; } if wet { people *= 0.55; cars *= 1.08; }
    // summer lives late and hides from the noon sun, winter goes home early; before Christmas everybody is out shopping
    let y = crate::year::Year::at(c).part; let night = h >= 20.5 || h < 3.0; people *= 1.0 + y[crate::year::SUMMER] * if night { 0.35 } else if (14.0..17.0).contains(&h) { -0.15 } else { 0.05 } + y[crate::year::SPRING] * if (11.0..21.0).contains(&h) { 0.15 } else { 0.0 } - y[crate::year::WINTER] * if night { 0.25 } else { 0.0 }; if m == 12 && (1..24).contains(&d) && (16.5..21.0).contains(&h) { people *= 1.25; }
    let more = if y[crate::year::SUMMER] > 0.5 && night { 3 } else if y[crate::year::SPRING] > 0.5 && (12.0..22.0).contains(&h) { 1 } else if y[crate::year::WINTER] > 0.5 && night { -2 } else { 0 };
    Week { day, date: now, h, party, playing: (9.0..23.0).contains(&h), violin: (day + (h / 2.0) as i64) % 2 != 0, visit: (9.0..20.0).contains(&h), morning: !wet && (6.0..10.0).contains(&h), sardana: !wet && ((day == 0 && (11.0..13.5).contains(&h)) || (day == 6 && (18.0..20.0).contains(&h))), shops, people: people.min(1.5), cars, tables: if wet || !open { 0 } else { more + if party { 10 } else if (13.0..16.0).contains(&h) || h >= 19.0 { if free { 8 } else { 6 } } else if (6.0..10.0).contains(&h) { 1 } else { 2 } }, free }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The timetable, the shops and everybody's plans hang on this.
    #[test] fn the_calendar_holds() {
        assert_eq!(days(1970, 1, 1), 0); assert_eq!(date(days(2028, 2, 29)), (2028, 2, 29)); assert_eq!(weekday(days(2026, 12, 29)), 2);
        for (d, h) in [(days(2026, 3, 29), 12.0), (days(2026, 10, 25), 12.0), (days(2026, 7, 1), 9.5), (days(2026, 1, 1), 9.5)] { let c = Clock { t: at(d, h) }; assert_eq!((c.today(), c.hour()), (d, h)); }
        let c = Clock { t: at(days(2026, 12, 19), 1.0) }; assert_eq!((c.weekday(), c.today() - c.service()), (5, 1)); assert!(week(&c, false).party && !week(&Clock { t: at(days(2026, 12, 26), 1.0) }, false).party);
        assert_eq!(date(easter(2027)), (2027, 3, 28)); assert_eq!((feast(days(2026, 4, 3)).0, lived(days(2026, 12, 8)), feast(days(2027, 5, 17)).1), ("Good Friday", 0, true));
        let cars = |m, d, h| week(&Clock { t: at(days(2026, m, d), h) }, false).cars; assert!(cars(11, 3, 28.0 - 24.0 + 0.5) < 0.12 && cars(11, 3, 8.2) > 1.0 && cars(11, 8, 8.2) < 0.3 && cars(12, 8, 8.2) < 0.3 && cars(8, 12, 8.2) < 0.75);
        let lit = |m, d| { let [q, s] = Clock { t: at(days(2026, m, d), 22.0) }.moon(); -(0..3).map(|k| q[k] * s[k]).sum::<f32>() }; assert!(lit(8, 28) > 0.98 && lit(8, 12) < -0.95); // full on 28 August 2026, and new on the 12th, when it hid the sun
        let c = Clock { t: at(days(2026, 6, 21), 14.0) }; assert!(c.sun().1 > 70.0 && (c.sunset() - 21.47).abs() < 0.1);
    }
}
