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
    pub fn text(&self) -> String { hm(self.t) }
    pub fn date(&self) -> String { let d = self.today(); let (_, m, q) = date(d); format!("{} {} {}", DAYS[weekday(d) as usize], q, MONTHS[m as usize - 1]) }
    /// The next time it is `h` o'clock.
    pub fn next(&self, h: f32) -> f64 { let mut d = self.today(); loop { let t = at(d, h); if t > self.t + 60.0 { return t; } d += 1; } }
    /// Compass bearing and height of the sun, in degrees.
    pub fn sun(&self) -> (f32, f32) { let (dec, eot) = dial(self.t); let h = (((self.t / 60.0).rem_euclid(1440.0) + eot + LON * 4.0) / 4.0 - 180.0) * PI / 180.0; let el = (LAT.sin() * dec.sin() + LAT.cos() * dec.cos() * h.cos()).asin(); let az = (-dec.cos() * h.sin()).atan2(dec.sin() * LAT.cos() - dec.cos() * LAT.sin() * h.cos()); ((az * 180.0 / PI).rem_euclid(360.0) as f32, (el * 180.0 / PI) as f32) }
    /// The hour of the day at which the sun goes down.
    pub fn sunset(&self) -> f32 { let u = self.today() as f64 * 86400.0 + 43200.0; let (dec, eot) = dial(u); let h = ((-0.01454 - LAT.sin() * dec.sin()) / (LAT.cos() * dec.cos())).acos() * 180.0 / PI / 15.0; (12.0 - eot / 60.0 - LON / 15.0 + ahead(u) / 3600.0 + h) as f32 }
}
/// `h` o'clock on a day.
pub fn at(day: i64, h: f32) -> f64 { midnight(day) + h as f64 * 3600.0 }
pub fn hm(t: f64) -> String { let m = ((t + ahead(t)) / 60.0 + 1e-6).floor() as i64; format!("{:02}:{:02}", m.div_euclid(60).rem_euclid(24), m.rem_euclid(60)) }
fn dial(t: f64) -> (f64, f64) { let y = date((t / 86400.0).floor() as i64).0; let n = t / 86400.0 - days(y, 1, 1) as f64 + 1.0; let g = TAU * (n - 81.0) / 364.0; (0.4093 * (TAU * (n - 81.0) / 365.25).sin(), 9.87 * (2.0 * g).sin() - 7.53 * g.cos() - 1.5 * g.sin()) }

/// What the week has in store, from src/people/week.js.
#[derive(Clone, Copy, Default)]
pub struct Week { pub day: i64, pub h: f32, pub party: bool, pub playing: bool, pub violin: bool, pub visit: bool, pub morning: bool, pub sardana: bool, pub shops: f32, pub people: f32, pub cars: f32, pub tables: i32 }
pub fn week(c: &Clock, wet: bool) -> Week {
    let (day, h) = (c.weekday(), c.hour()); let weekend = day == 0 || day == 6; let party = (day == 5 || day == 6) && !(3.0..21.0).contains(&h); let open = h >= 8.0 || h < if party { 2.0 } else { 1.0 };
    let shops = if day == 0 { if (9.0..15.0).contains(&h) { 0.25 } else { 0.08 } } else if (10.0..20.5).contains(&h) { if day == 6 && h > 14.0 { 0.7 } else { 0.95 } } else if (8.0..22.0).contains(&h) { 0.45 } else { 0.06 };
    // how full the pavements and the roads are, hour by hour
    const P: [f32; 24] = [0.22, 0.12, 0.08, 0.06, 0.05, 0.08, 0.2, 0.5, 0.85, 0.8, 0.75, 0.85, 0.95, 1.0, 0.95, 0.8, 0.85, 1.0, 1.1, 1.1, 1.0, 0.75, 0.5, 0.35]; const C: [f32; 24] = [0.3, 0.2, 0.14, 0.1, 0.12, 0.25, 0.5, 0.95, 1.1, 1.0, 0.85, 0.85, 0.9, 1.0, 1.0, 0.9, 0.95, 1.1, 1.15, 1.0, 0.85, 0.6, 0.45, 0.35];
    let mix = |q: &[f32; 24]| { let i = h as usize % 24; q[i] + (q[(i + 1) % 24] - q[i]) * h.fract() }; let people = if weekend { if (6.0..10.0).contains(&h) { 0.5 } else { 1.1 } } else { 1.0 } * if party { 2.2 } else { 1.0 } * if wet { 0.55 } else { 1.0 };
    Week { day, h, party, playing: (9.0..23.0).contains(&h), violin: (day + (h / 2.0) as i64) % 2 != 0, visit: (9.0..20.0).contains(&h), morning: !wet && (6.0..10.0).contains(&h), sardana: !wet && ((day == 0 && (11.0..13.5).contains(&h)) || (day == 6 && (18.0..20.0).contains(&h))), shops, people: (mix(&P) * people).min(1.3), cars: mix(&C) * if weekend { 0.72 } else { 1.0 }, tables: if wet || !open { 0 } else if party { 10 } else if (13.0..16.0).contains(&h) || h >= 19.0 { if weekend { 8 } else { 6 } } else { 2 } }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The timetable, the shops and everybody's plans hang on this.
    #[test] fn the_calendar_holds() {
        assert_eq!(days(1970, 1, 1), 0); assert_eq!(date(days(2028, 2, 29)), (2028, 2, 29)); assert_eq!(weekday(days(2026, 12, 29)), 2);
        for (d, h) in [(days(2026, 3, 29), 12.0), (days(2026, 10, 25), 12.0), (days(2026, 7, 1), 9.5), (days(2026, 1, 1), 9.5)] { let c = Clock { t: at(d, h) }; assert_eq!((c.today(), c.hour()), (d, h)); }
        let c = Clock { t: at(days(2026, 12, 26), 1.0) }; assert_eq!((c.weekday(), c.today() - c.service()), (5, 1)); assert!(week(&c, false).party);
        let c = Clock { t: at(days(2026, 6, 21), 14.0) }; assert!(c.sun().1 > 70.0 && (c.sunset() - 21.47).abs() < 0.1);
    }
}
