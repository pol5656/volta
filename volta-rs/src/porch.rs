// The way up to the door of a church: how high the door lies over the street, a landing before it, and steps down to the ground, straight on where there is room, to the sides where there is not.
// In the church's own frame: u along it (the front looks to -u, at -a - 0.25), v across.
use crate::cell::{Built, Maker};
use crate::models::{nm, rgba, V};
use crate::steps::{rail, Tread};
use crate::world::KERB;

const RISER: f32 = 0.16; const GO: f32 = 0.33; const DEEP: f32 = 1.5; const MOST: f32 = 4.8;
/// Steps from the edge of the landing: the middle of that edge, which way they go down, half their width, how many.
#[derive(Clone, Debug)] pub struct Flight { pub at: [f32; 2], pub way: [f32; 2], pub half: f32, pub n: usize }
/// y: the floor of the church. half: of the landing, nought when there is no room for one.
#[derive(Clone, Debug)] pub struct Porch { pub y: f32, pub front: f32, pub half: f32, pub flights: Vec<Flight> }

/// How many steps lead from height y down to the ground, or None when something is in the way. The last one that is still over the ground counts.
fn down(ground: &impl Fn(f32, f32) -> f32, barred: &impl Fn(f32, f32) -> bool, at: [f32; 2], way: [f32; 2], half: f32, y: f32) -> Option<usize> {
    let across = [-way[1], way[0]]; let row = |s: f32| [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(|k| [at[0] + way[0] * s + across[0] * half * k, at[1] + way[1] * s + across[1] * half * k]);
    for k in 1..=(MOST * 2.0 / RISER) as usize { let r = row(GO * k as f32); let top = y - RISER * k as f32; let (lo, hi) = r.iter().map(|p| ground(p[0], p[1]) + KERB).fold((f32::MAX, f32::MIN), |s, h| (s.0.min(h), s.1.max(h))); if if hi - lo < 0.22 { hi } else { lo } >= top - 0.02 { return Some(k - 1); } if r.iter().any(|p| barred(p[0], p[1])) { return None; } } None
}
pub fn plan(ground: &impl Fn(f32, f32) -> f32, barred: &impl Fn(f32, f32) -> bool, a: f32, b: f32, bn: f32, door: f32, least: f32, own: Option<f32>) -> Porch {
    let front = -a - 0.25; let half = (door + 1.3).min(bn).max(door + 0.7);
    let most = |deep: f32| (0..=2).flat_map(|i| (-4..=4).map(move |k| (i, k))).map(|(i, k)| ground(front - deep * i as f32 / 2.0, half * k as f32 / 4.0)).fold(f32::MIN, f32::max) + KERB;
    // the middle of what the church stands on: the floor would like to be there
    let mean = (0..=6).flat_map(|i| (0..=4).map(move |k| (i, k))).map(|(i, k)| ground(-a + 2.0 * a * i as f32 / 6.0, -b + 2.0 * b * k as f32 / 4.0)).sum::<f32>() / 35.0;
    let clear = |deep: f32| (-4..=4).all(|k| !barred(front - deep, half * k as f32 / 4.0) && !barred(front - deep / 2.0, half * k as f32 / 4.0));
    for deep in [DEEP, 1.1] { if !clear(deep) { continue; } let street = most(deep); let want = own.unwrap_or((mean - street).clamp(least, MOST)); let steps = (want / RISER).round() as i32;
        for k in (0..=steps).rev() { let y = street + 0.02 + k as f32 * RISER; if let Some(n) = down(ground, barred, [front - deep, 0.0], [-1.0, 0.0], half, y) { return Porch { y, front, half, flights: vec![Flight { at: [front - deep, 0.0], way: [-1.0, 0.0], half, n }] }; }
            let l: Vec<Flight> = [-1.0f32, 1.0].iter().filter_map(|s| { let at = [front - deep / 2.0, half * s]; down(ground, barred, at, [0.0, *s], deep / 2.0, y).map(|n| Flight { at, way: [0.0, *s], half: deep / 2.0, n }) }).collect(); if !l.is_empty() { return Porch { y, front, half, flights: l }; } } }
    Porch { y: most(0.6) + 0.02, front, half: 0.0, flights: Vec::new() }
}
impl Porch {
    /// How far the landing reaches from the front.
    fn deep(&self) -> f32 { self.flights.first().map_or(0.0, |f| if f.way[0] < 0.0 { self.front - f.at[0] } else { f.half * 2.0 }) }
    /// A terrace as wide as told, with steps all along its front, down to the lowest ground there.
    pub fn terrace(ground: &impl Fn(f32, f32) -> f32, front: f32, deep: f32, half: f32) -> Porch { let u = front - deep; let y = (0..=4).flat_map(|i| (-6..=6).map(move |k| (i, k))).map(|(i, k)| ground(front - deep * i as f32 / 4.0, half * k as f32 / 6.0)).fold(f32::MIN, f32::max) + KERB + 0.02; let n = down(ground, &|_, _| false, [u, 0.0], [-1.0, 0.0], half, y).unwrap_or(8); Porch { y, front, half, flights: vec![Flight { at: [u, 0.0], way: [-1.0, 0.0], half, n }] } }
    pub fn lay(&self, ground: &impl Fn(f32, f32) -> f32, at: &impl Fn(f32, f32) -> [f32; 2], stone: [f32; 3], m: &mut Maker, out: &mut Built) {
        if self.half == 0.0 { return; } let (top, front, side) = (rgba(stone, 1.0), rgba(stone.map(|v| v * 0.62), 1.0), rgba(stone.map(|v| v * 0.78), 1.0)); let o = at(0.0, 0.0); let e = at(1.0, 0.0); let d = [e[0] - o[0], e[1] - o[1]];
        let mut quad = |q: [([f32; 2], f32); 4], n: [f32; 3], col: u32| { let i = m.v.len() as u32; let n = [d[0] * n[0] - d[1] * n[2], n[1], d[1] * n[0] + d[0] * n[2]]; for (p, y) in q { let w = at(p[0], p[1]); m.v.push(V { pos: [w[0] - m.ox, y, w[1] - m.oz], nm: nm(n, 18), col, uv: 0 }); } m.i.extend([i, i + 1, i + 2, i, i + 2, i + 3]); };
        let foot = |p: [f32; 2]| ground(p[0], p[1]) - 0.2;
        // the landing, walled on the sides that have no steps
        let (y, h, u0, u1) = (self.y, self.half, self.front - self.deep(), self.front + 0.3); let c = [[u0, -h], [u0, h], [u1, h], [u1, -h]]; quad(c.map(|p| (p, y)), [0.0, 1.0, 0.0], top);
        for (p, q, n) in [(c[0], c[1], [-1.0, 0.0, 0.0]), (c[1], c[2], [0.0, 0.0, 1.0]), (c[3], c[0], [0.0, 0.0, -1.0])] { quad([(p, y), (q, y), (q, foot(q).min(y)), (p, foot(p).min(y))], n, side); }
        let world = |q: [[f32; 2]; 4]| q.map(|p| at(p[0], p[1])); out.stairs.push(Tread { q: world(c), from: y, top: y }); let mut bars = Vec::new();
        for f in &self.flights { let ac = [-f.way[1], f.way[0]]; let p = |s: f32, k: f32| [f.at[0] + f.way[0] * s + ac[0] * f.half * k, f.at[1] + f.way[1] * s + ac[1] * f.half * k];
            for k in 1..=f.n { let t = y - RISER * k as f32; let (s0, s1) = (GO * (k - 1) as f32, GO * k as f32); let q = [p(s0, -1.0), p(s0, 1.0), p(s1, 1.0), p(s1, -1.0)]; quad(q.map(|v| (v, t)), [0.0, 1.0, 0.0], top);
                quad([(q[0], t + RISER), (q[1], t + RISER), (q[1], t), (q[0], t)], [f.way[0], 0.0, f.way[1]], front); for (a, b, k) in [(q[0], q[3], -1.0f32), (q[1], q[2], 1.0)] { quad([(a, t), (b, t), (b, foot(b).min(t)), (a, foot(a).min(t))], [ac[0] * k, 0.0, ac[1] * k], side); }
                if k == f.n { quad([(q[2], t), (q[3], t), (q[3], foot(q[3]).min(t)), (q[2], foot(q[2]).min(t))], [f.way[0], 0.0, f.way[1]], front); }
                out.stairs.push(Tread { q: world([q[3], q[2], q[1], q[0]]), from: t - RISER, top: t }); }
            // something to hold on both sides of a long flight
            if f.n >= 6 { let long = GO * f.n as f32; let n = (long / 1.5).ceil() as usize; for side in [-1.0f32, 1.0] { let e = p(0.0, side); if y - ground(e[0], e[1]) < 0.6 { continue; } let at2 = |i: usize| { let s = (long - 0.1) * i as f32 / n as f32 + 0.05; let q = p(s, side * (1.0 - 0.07 / f.half)); (at(q[0], q[1]), y - RISER * ((s / GO).floor() + 1.0).min(f.n as f32)) }; for i in 0..n { bars.push((at2(i), at2(i + 1), i + 1 == n)); } } } }
        // the open sides of a high landing
        if y - foot([u0, 0.0]) > 0.9 { let g = 0.07; let straight = self.flights[0].way[0] < 0.0; let has = |s: f32| self.flights.iter().any(|f| f.way[1] == s); if !straight { let n = (h * 2.0 / 1.5).ceil() as usize; for i in 0..n { let q = |i: usize| (at(u0 + g, -h + g + (h - g) * 2.0 * i as f32 / n as f32), y); bars.push((q(i), q(i + 1), i + 1 == n)); } } for s in [-1.0f32, 1.0] { if (straight || !has(s)) && y - ground(u0, s * h) > 0.6 { bars.push(((at(u0 + g, s * (h - g)), y), (at(self.front - g, s * (h - g)), y), true)); } } }
        for (a, b, last) in bars { let (p, q) = (a.0, b.0); out.solid.push([p[0], p[1], q[0], q[1]]); rail(m, a, b, last); }
    }
}
#[cfg(test)]
mod tests {
    /// Every church of the city, with the streets in the way but not the houses: the door is never under the ground, and steps that are there reach it.
    #[test]
    fn every_door_can_be_reached() {
        let root = env!("CARGO_MANIFEST_DIR"); let mut land = crate::world::Land::load(&format!("{root}/../public/data/land.json")).unwrap(); land.even(&format!("{root}/data/ground.json")).unwrap(); let net = crate::world::Net::load(&format!("{root}/../public/data")).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{root}/data/extra.json")).unwrap()).unwrap(); let (mut all, mut straight, mut sides, mut none, mut steep) = (0, 0, 0, 0, Vec::new());
        for c in v.as_object().unwrap().values().flat_map(|v| crate::extra::list(v, "church")) { let n = |k: usize| c[k].as_f64().unwrap() as f32; let (mid, mut d, a, b) = ([n(0), n(1)], [n(2), n(3)], n(4), n(5)); let far = |s: f32| { let p = [mid[0] + d[0] * a * s, mid[1] + d[1] * a * s]; net.nearest(p[0], p[1], 60.0, 9).map_or(99.0, |q| (q.at.x - p[0]).hypot(q.at.z - p[1])) }; if far(1.0) < far(-1.0) { d = [-d[0], -d[1]]; }
            let at = |u: f32, w: f32| [mid[0] + d[0] * u - d[1] * w, mid[1] + d[1] * u + d[0] * w]; let ground = |u: f32, w: f32| { let p = at(u, w); land.height(p[0], p[1]) }; let barred = |u: f32, w: f32| { let p = at(u, w); net.nearest(p[0], p[1], 30.0, 9).is_some_and(|q| (q.at.x - p[0]).hypot(q.at.z - p[1]) < net.w[q.e as usize] / 2.0) }; let bn = if b > 6.5 { b * 0.58 } else { b }; let door = (bn * 0.32).clamp(0.9, 1.7);
            let p = super::plan(&ground, &barred, a, b, bn, door, 0.48, None); all += 1; assert!(p.y >= ground(-a - 0.3, 0.0), "{c}"); match p.flights.first() { None => none += 1, Some(f) if f.way[0] < 0.0 => straight += 1, _ => sides += 1 }
            for f in &p.flights { let s = super::GO * f.n as f32; let e = [f.at[0] + f.way[0] * (s + 0.1), f.at[1] + f.way[1] * (s + 0.1)]; let gap = p.y - super::RISER * f.n as f32 - ground(e[0], e[1]); if gap > 0.5 { steep.push((gap, c[8].as_str().unwrap_or("").to_string())); } } }
        println!("{all} churches: steps straight on {straight}, to the sides {sides}, no room {none}; a high last step at {steep:?}"); assert!(steep.len() < 5);
    }
}
