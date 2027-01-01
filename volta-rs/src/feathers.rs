// The sounds of a pigeon heard from its own back, worked out when the game starts: wingbeats, wings that fold and open, the air in a dive, somebody flown past, claws on stone, and what it leaves behind.
use std::f32::consts::{PI, TAU};

pub const RATE: f32 = 32000.0;
/// Hiss without end, the same each time.
struct Air(u32);
impl Air { fn next(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0 as f32 / 2147483648.0 - 1.0 } }
/// Lets a band through that may move from one dot to the next.
#[derive(Default)] struct Band { lo: f32, mid: f32 }
impl Band { fn pass(&mut self, x: f32, hz: f32, q: f32) -> f32 { let f = 2.0 * (PI * hz.clamp(20.0, 5000.0) / RATE).sin(); self.lo += f * self.mid; let hi = x - self.lo - self.mid / q; self.mid += f * hi; self.mid / q.max(1.0).sqrt() } }
/// Up in `a` seconds from `at`, and down again by half every `h`.
fn hit(t: f32, at: f32, a: f32, h: f32) -> f32 { let t = t - at; if t < 0.0 { 0.0 } else { (t / a).min(1.0) * 0.5f32.powf((t - a).max(0.0) / h) } }
fn bell(t: f32, at: f32, w: f32) -> f32 { (-((t - at) / w).powi(2)).exp() }
fn make(secs: f32, loud: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> { let n = (secs * RATE) as usize; let mut v: Vec<f32> = (0..n).map(|i| f(i as f32 / RATE)).collect(); let most = v.iter().fold(1e-6f32, |a, b| a.max(b.abs())); for (i, s) in v.iter_mut().enumerate() { *s *= loud / most * ((n - i) as f32 / (0.02 * RATE)).min(1.0); } v }

/// Every sound by its name. Those whose names end in a number take turns; the last one, `rush`, has no end.
pub fn all() -> Vec<(String, Vec<f32>)> {
    let mut l: Vec<(String, Vec<f32>)> = Vec::new();
    // down goes the wing, with its weight; up it comes, with hardly any
    for k in 0..4u32 { let (mut air, mut a, mut b, mut c) = (Air(7717 + k * 977), Band::default(), Band::default(), Band::default()); let j = 0.90 + 0.07 * k as f32; l.push((format!("wingbeat{k}"), make(0.24, 0.85, |t| { let x = air.next(); let down = hit(t, 0.0, 0.016, 0.026); let up = hit(t, 0.118 * j, 0.022, 0.016) * 0.33; a.pass(x, (330.0 + 620.0 * bell(t, 0.03, 0.03)) * j, 1.1) * (down + up) * 1.5 + b.pass(x, 3300.0 * j, 0.9) * hit(t, 0.006, 0.007, 0.011) * 0.30 + c.pass(x, 1180.0 * j, 14.0) * down * 0.5 + (TAU * (105.0 * t - 130.0 * t * t)).sin() * hit(t, 0.0, 0.010, 0.022) * 0.55 }))); }
    { let (mut air, mut a, mut b) = (Air(4001), Band::default(), Band::default()); l.push(("tuck".into(), make(0.34, 0.7, |t| { let x = air.next(); a.pass(x, 2100.0 - 4600.0 * t.min(0.34), 1.3) * (hit(t, 0.0, 0.02, 0.035) + hit(t, 0.07, 0.015, 0.05) * 0.8) + b.pass(x, 420.0, 1.0) * hit(t, 0.06, 0.03, 0.05) * 0.9 }))); }
    // the wings open against all that wind, and the feathers flutter until they hold
    { let (mut air, mut a, mut b) = (Air(9103), Band::default(), Band::default()); l.push(("unfurl".into(), make(0.95, 0.95, |t| { let x = air.next(); let fl = 1.0 - 0.55 * (0.5 + 0.5 * (TAU * (34.0 * t - 11.0 * t * t)).sin()) * (1.0 - t).max(0.0); (TAU * (78.0 * t - 34.0 * t * t)).sin() * hit(t, 0.0, 0.012, 0.055) * 1.1 + a.pass(x, 260.0 + 1250.0 * bell(t, 0.09, 0.13), 0.9) * hit(t, 0.0, 0.03, 0.13) * 1.7 * fl + b.pass(x, 2600.0 - 1500.0 * t, 1.0) * hit(t, 0.015, 0.02, 0.07) * 0.45 * fl }))); }
    for k in 0..3u32 { let (mut air, mut a, mut b) = (Air(1213 + k * 331), Band::default(), Band::default()); let j = 0.92 + 0.08 * k as f32; l.push((format!("flyby{k}"), make(0.55, 0.9, |t| { let x = air.next(); let e = bell(t, 0.17, if t < 0.17 { 0.07 } else { 0.13 }); a.pass(x, (420.0 + 1500.0 * bell(t, 0.15, 0.08)) * j, 1.5) * e * 1.5 + b.pass(x, 210.0, 1.0) * e * 0.9 }))); }
    { let (mut air, mut a, mut b) = (Air(5501), Band::default(), Band::default()); l.push(("alight".into(), make(0.50, 0.75, |t| { let x = air.next(); let fl: f32 = (0..4).map(|k| hit(t, 0.072 * k as f32, 0.012, 0.016) * (1.0 - 0.2 * k as f32)).sum(); a.pass(x, 620.0, 1.0) * fl * 1.3 + b.pass(x, 3000.0, 2.2) * (hit(t, 0.145, 0.001, 0.007) + hit(t, 0.205, 0.001, 0.007) * 0.8) * 1.4 }))); }
    for k in 0..3u32 { let (mut air, mut a) = (Air(6007 + k * 57), Band::default()); l.push((format!("claw{k}"), make(0.07, 0.6, |t| a.pass(air.next(), 2500.0 + 350.0 * k as f32, 3.0) * (hit(t, 0.0, 0.0008, 0.004) + hit(t, 0.011 + 0.003 * k as f32, 0.0008, 0.003) * 0.6)))); }
    l.push(("plop".into(), make(0.13, 0.6, |t| (TAU * (330.0 * t + 1700.0 * t * t)).sin() * hit(t, 0.0, 0.008, 0.02))));
    { let (mut air, mut a, mut b) = (Air(3307), Band::default(), Band::default()); l.push(("splat".into(), make(0.30, 0.9, |t| { let x = air.next(); a.pass(x, 1500.0 - 3200.0 * t.min(0.3), 0.9) * (hit(t, 0.0, 0.002, 0.016) + hit(t, 0.045, 0.002, 0.010) * 0.5 + hit(t, 0.085, 0.002, 0.008) * 0.3) * 1.5 + b.pass(x, 320.0, 2.0) * hit(t, 0.0, 0.004, 0.03) }))); }
    // the air in a dive: a roar with a whistle in it, its end laid over its beginning
    { let (mut air, mut a, mut b, mut c) = (Air(8089), Band::default(), Band::default(), Band::default()); let lap = (0.5 * RATE) as usize; let secs = 4.0; let mut v = make(secs + 0.5, 0.9, |t| { let x = air.next(); let s = (TAU * t / 2.0).sin(); let g = 1.0 + 0.18 * (TAU * t * 3.5).sin() + 0.12 * (TAU * t * 5.25 + 1.0).sin(); (a.pass(x, 520.0 + 90.0 * s, 0.8) * 1.2 + b.pass(x, 1900.0 + 130.0 * s, 5.0) * 0.55 + c.pass(x, 2750.0 - 160.0 * s, 9.0) * 0.28) * g }); let n = v.len() - lap; for i in 0..lap { let k = i as f32 / lap as f32; v[i] = v[i] * (k * PI / 2.0).sin() + v[n + i] * (k * PI / 2.0).cos(); } v.truncate(n); l.push(("rush".into(), v)); }
    l
}
#[cfg(test)] mod tests {
    #[test] fn every_sound_is_sound() { for (n, v) in super::all() { let most = v.iter().fold(0.0f32, |a, b| a.max(b.abs())); assert!(v.iter().all(|s| s.is_finite()) && most > 0.3 && most <= 1.3, "{n}: {most}"); } }
}
