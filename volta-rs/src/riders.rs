// Who sits on the bikes and scooters: everybody of the cast can, each dressed in their own way, with their feet on the pedals and their hands on the bars.
use crate::body::{Joints, Rigs};
use crate::life::{Car, KINDS};
use crate::models::{nm, rgba, Library, V};
use crate::world::hash;
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::TAU;

/// The red hire bike, a bike of one's own, a scooter.
pub const HIRE: usize = 0; pub const CITY: usize = 1; pub const MOTO: usize = 2;
/// Where a rider touches the machine: hips and how far they bend forward, the right grip, and the middle of the cranks with their length.
pub struct Perch { pub hip: Vec3, pub lean: f32, pub grip: Vec3, pub crank: Vec3, pub arm: f32 }
pub const PERCH: [Perch; 3] = [Perch { hip: Vec3::new(0.0, 1.055, 0.40), lean: 0.24, grip: Vec3::new(0.31, 1.165, -0.13), crank: Vec3::new(0.13, 0.30, 0.12), arm: 0.17 }, Perch { hip: Vec3::new(0.0, 1.03, 0.25), lean: 0.20, grip: Vec3::new(0.297, 1.02, -0.27), crank: Vec3::new(0.115, 0.275, 0.015), arm: 0.17 }, Perch { hip: Vec3::new(0.0, 0.87, 0.17), lean: 0.12, grip: Vec3::new(0.34, 1.045, -0.17), crank: Vec3::new(0.155, 0.34, -0.24), arm: 0.0 }];
const ON_BIKES: [&str; 16] = ["office_woman", "linen_woman", "student_f", "student_m", "skater", "tourist_man", "tourist_woman", "dad", "mum", "polo_man", "hijab_woman", "runner_man", "biker_woman", "office_man", "hoodie_man", "teen"];
const ON_MOTOS: [&str; 12] = ["biker_woman", "bomber_man", "suit_man", "student_m", "polo_man", "gilet_man", "office_man", "hoodie_man", "student_f", "office_woman", "builder", "chore_man"];
pub const HELMETS: [[f32; 3]; 7] = [[0.80, 0.78, 0.74], [0.03, 0.03, 0.035], [0.50, 0.03, 0.03], [0.05, 0.12, 0.35], [0.80, 0.42, 0.04], [0.16, 0.30, 0.20], [0.40, 0.42, 0.44]];

/// Eight steps of the pedals near, one shape for afar; on a scooter riding and waiting with a foot down.
type Seated = (usize, Vec<usize>, usize);
pub struct Riders { pub frames: [Vec<[usize; 2]>; 3], on: [Vec<Seated>; 3] }
impl Riders {
    pub fn new(rigs: &Rigs, lib: &mut Library) -> Result<Riders, String> {
        let find = |lib: &Library, n: String| lib.pair(&n).ok_or(format!("the models lack {n}. Run: node volta-rs/bake/bake.mjs small")); let bikes = |lib: &Library, k: &str| (0..8).map(|i| find(lib, format!("{k}/{i}"))).collect::<Result<Vec<_>, _>>(); let frames = [bikes(lib, "hirebike")?, bikes(lib, "citybike")?, vec![find(lib, "moto_bare".into())?]];
        let mut sit = |m: usize, names: &[&str]| -> Vec<Seated> { names.iter().filter_map(|n| rigs.rigs.iter().position(|r| r.name == *n)).map(|who| { let mut make = |k: usize, grain: usize| { let j = rigs.ride(who, &PERCH[m], k as f32 / 8.0 * TAU, m == MOTO && k == 1); let (mut v, mut i) = (Vec::new(), Vec::new()); rigs.skin(who, None, &j, Vec3::ZERO, grain, &mut v, &mut i); if m == MOTO || who % 3 == 0 { helmet(&j, HELMETS[(who * 5 + m) % 7], m == MOTO, &mut v, &mut i); } let n = format!("ride:{}/{m}/{k}/{grain}", rigs.rigs[who].name); lib.add(&n, &v, &i); lib.find(&n).unwrap() }; let near = (0..if m == MOTO { 2 } else { 8 }).map(|k| make(k, 1)).collect(); (who, near, make(0, 2)) }).collect() };
        let on = [sit(HIRE, &ON_BIKES), sit(CITY, &ON_BIKES), sit(MOTO, &ON_MOTOS)]; Ok(Riders { frames, on })
    }
    /// What a rider with this number rides.
    pub fn mount(c: &Car) -> Option<usize> { match KINDS[c.kind].id { "cyclist" => Some(Self::bike(c.id as i32)), "moto_scooter" => Some(MOTO), _ => None } }
    pub fn bike(id: i32) -> usize { if hash(id, 45) < 0.42 { HIRE } else { CITY } }
    /// Who they are, and how they are dressed.
    pub fn who(&self, m: usize, id: i32) -> (usize, u16) { let l = &self.on[m]; (l[(hash(id, 41) * l.len() as f32) as usize % l.len()].0, (hash(id, 43) * 23.99) as u16) }
    /// The machine and whoever sits on it: near and far shape and tint of each. roll: metres ridden.
    pub fn shapes(&self, m: usize, id: i32, roll: f32, still: bool, tint: u32) -> [([usize; 2], u32); 2] {
        let (who, look) = self.who(m, id); let step = ((roll * 0.35).rem_euclid(1.0) * 8.0) as usize % 8; let s = self.on[m].iter().find(|s| s.0 == who).unwrap(); let f = &self.frames[m]; let k = if m == MOTO { still as usize } else { step };
        [([f[step % f.len()][0], f[0][1]], tint), ([s.1[k], s.2], crate::dress::tint(who, look))]
    }
}
/// A helmet round a head: a shell open over the face, and for a scooter a dark visor.
pub fn helmet(j: &Joints, col: [f32; 3], full: bool, v: &mut Vec<V>, i: &mut Vec<u32>) {
    const N: usize = 14; const M: usize = 8; let (at, q) = (j.p[5] + j.q[5] * Vec3::new(0.0, 0.085, -0.005), Mat3::from_quat(j.q[5])); let size = Vec3::new(0.118, 0.135, 0.140);
    let mut shell = |a0: f32, a1: f32, low: &dyn Fn(f32) -> f32, high: f32, r: f32, mat: u32, c: [f32; 3]| { let o = v.len() as u32; for b in 0..=M { for a in 0..=N { let g = a0 + (a1 - a0) * a as f32 / N as f32; let e = low(g) + (high - low(g)) * b as f32 / M as f32; let n = Vec3::new(g.sin() * e.cos(), e.sin(), -g.cos() * e.cos()); v.push(V { pos: (at + q * (n * size * r)).to_array(), nm: nm((q * n).to_array(), mat), col: rgba(c, 1.0), uv: 0 }); } } let w = N as u32 + 1; for b in 0..M as u32 { for a in 0..N as u32 { let k = o + b * w + a; i.extend([k, k + 1, k + w + 1, k, k + w + 1, k + w]); } } };
    // the lower edge climbs from the neck over the ears to the brow
    let edge = move |g: f32| { let f = g.cos(); if full { if f > 0.35 { 0.45 } else { -0.75 + 0.5 * (f + 1.0) * 0.4 } } else if f > 0.0 { 0.42 } else { 0.18 } }; shell(-3.1416, 3.1416, &edge, 1.5707, 1.0, 2, col); if full { shell(-1.25, 1.25, &|_| -0.02, 0.62, 1.05, 4, [0.03, 0.035, 0.04]); }
}
/// A body on its machine, as the points of a fall want it: moved from the machine's place into the world.
pub fn moved(j: &Joints, at: Vec3, q: Quat) -> Joints { let mut o = *j; for k in 0..o.p.len() { o.p[k] = at + q * j.p[k]; o.q[k] = q * j.q[k]; } o }
