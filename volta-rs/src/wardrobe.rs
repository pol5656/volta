// What everybody wears at each time of the year. The cast was modelled for a mild day; here the same bodies get sleeves, long legs, coats, scarves and wool hats for the cold, and roll their sleeves up or put on a straw hat for the heat.
// A garment covers whole triangles, so it is worked out once when the game starts: all four wardrobes have the same corners in the same order, and to change is only to write other ones over them.
use crate::body::B;
use crate::models::{nm, V};
use crate::world::hash;
use glam::Vec3;
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Colours of a look: the eleven that were baked, and those of the wardrobe.
pub const COLOURS: usize = 17;
const SKIN: u8 = 1; const TOP: u8 = 3; const JACKET: u8 = 4; const BOTTOM: u8 = 5; const SHOES: u8 = 6; const COAT: u8 = 11; const TIGHTS: u8 = 12; const SCARF: u8 = 13; const WOOL: u8 = 14; const STRAW: u8 = 15; const GLOVE: u8 = 16;
/// 0 the heat, 1 mild, as they were modelled, 2 cool, 3 the cold.
pub const MILD: usize = 1;
/// Which one the day asks for: the average of the time of year, so that a whole month agrees.
pub fn level(c: &crate::clock::Clock) -> usize { let t = crate::year::average(c); if t > 22.5 { 0 } else if t > 16.6 { 1 } else if t > 13.6 { 2 } else { 3 } }

#[derive(Clone, Copy, PartialEq, Eq, Hash)] enum Part { Hand, Fore, Arm, Thigh, Shin, Foot, Trunk, Head }
fn part(bone: u8) -> Part { match bone { 9 | 13 | 22..=25 => Part::Hand, 8 | 12 => Part::Fore, 7 | 11 => Part::Arm, 14 | 18 => Part::Thigh, 15 | 19 => Part::Shin, 16 | 17 | 20 | 21 => Part::Foot, 4 | 5 => Part::Head, _ => Part::Trunk } }
/// What covers a triangle: whose colour, and how many metres it stands off the body.
fn worn(n: &str, level: usize, p: Part, slot: u8) -> (u8, f32) {
    let is = |l: &[&str]| l.iter().any(|k| n.starts_with(k)); let same = (slot, 0.0); let legs = matches!(p, Part::Thigh | Part::Shin); let above = matches!(p, Part::Arm | Part::Fore | Part::Trunk); let runs = is(&["runner"]); let coated = is(&["bomber", "gilet", "puffer", "trench", "suit", "hijab"]); let apron = is(&["waiter", "sweeper", "builder", "hoodie"]);
    match level {
        0 => match (p, slot) {
            (Part::Fore, TOP) if is(&["office_man", "waiter", "linen", "gilet", "hoodie"]) => (SKIN, -0.012),
            (Part::Fore, JACKET) if is(&["suit"]) => (SKIN, -0.010), (_, JACKET) if is(&["suit"]) => (TOP, -0.007),
            (Part::Shin, BOTTOM) if is(&["polo", "chore", "hoodie"]) => (SKIN, -0.012), _ => same },
        2 | 3 => { let cold = level == 3; let k = if cold { 1.0 } else { 0.45 };
            if legs && slot == SKIN { return if runs { (BOTTOM, 0.004) } else if is(&["office_woman", "dress", "old_woman", "boss", "mum", "shopper"]) { (TIGHTS, 0.002) } else { (BOTTOM, if p == Part::Shin { 0.017 } else { 0.012 }) }; }
            if p == Part::Foot && slot == SKIN { return (SHOES, 0.006); } if p == Part::Hand && slot == SKIN && cold && is(&["old", "biker", "trench", "puffer", "mum", "boss", "runner", "teen", "bomber"]) { return (GLOVE, 0.003); }
            if runs || apron { let own = if is(&["runner_woman", "sweeper"]) { JACKET } else { TOP }; return if above && slot == SKIN { (own, 0.006) } else { same }; }
            if coated { return if p == Part::Trunk && slot == SKIN { (TOP, 0.003) } else { same }; }
            let gown = is(&["dress", "old_woman", "boss"]); if above && matches!(slot, SKIN | TOP) || above && gown && slot == JACKET { return (COAT, match p { Part::Trunk => 0.022, Part::Arm => 0.018, _ => 0.016 } * k); }
            if p == Part::Thigh && (slot == TOP || cold && gown && slot == JACKET) { return (COAT, 0.024 * k); } same }
        _ => same }
}
/// Whether somebody of this kind can wear a hat: not over another one, a hood or headphones.
fn bald(n: &str) -> bool { !["skater", "old_man", "builder", "tourist", "sweeper", "hoodie", "hijab", "student_m", "runner_woman"].iter().any(|k| n.starts_with(k)) }

/// The colours the wardrobe adds to a look, four bytes each; what nobody of this look has is clear, and the shader leaves it out.
pub fn colours(who: usize, look: usize, out: &mut Vec<u8>) {
    let h = |k: i32| hash((who * 64 + look) as i32, k); let pick = |l: &[[u8; 3]], v: f32| l[(v * l.len() as f32) as usize % l.len()]; let mut put = |c: [u8; 3], on: bool| out.extend([c[0], c[1], c[2], if on { 255 } else { 0 }]);
    let coats: [[u8; 3]; 14] = [[38, 45, 64], [36, 37, 40], [172, 138, 96], [72, 80, 58], [112, 115, 120], [106, 44, 52], [168, 124, 58], [44, 86, 100], [198, 188, 168], [148, 78, 52], [58, 66, 92], [92, 74, 60], [60, 92, 78], [150, 152, 156]]; let wool: [[u8; 3]; 14] = [[176, 48, 44], [206, 158, 60], [212, 204, 186], [52, 92, 118], [40, 44, 58], [120, 134, 104], [186, 112, 104], [128, 130, 136], [96, 48, 72], [198, 104, 52], [84, 120, 150], [46, 92, 76], [222, 218, 208], [70, 58, 96]];
    put(match look { 24..28 => [40, 48, 72], 28..32 => pick(&[[172, 138, 96], [38, 45, 64], [112, 115, 120], [198, 188, 168]], h(1)), _ => pick(&coats, h(1)) }, true); put(pick(&[[34, 35, 38], [44, 48, 62], [78, 60, 54], [82, 40, 48], [96, 98, 104]], h(2)), true);
    let s = pick(&wool, h(3)); put(s, h(4) < 0.68); put(if h(5) < 0.4 { s } else { pick(&wool, h(6)) }, h(7) < 0.42); put(pick(&[[214, 188, 136], [226, 210, 172], [190, 158, 108], [222, 220, 212]], h(8)), h(9) < 0.22); put(pick(&[[34, 35, 38], [70, 50, 40], [96, 98, 104], [52, 60, 84]], h(10)), true);
}

/// Hats off, for whoever wears a helmet.
pub fn bare(v: &mut [V], head: Vec3) { for q in v { if q.nm >> 24 == 30 && matches!(q.col as u8, WOOL | STRAW) { q.pos = head.to_array(); } } }

/// The cast as it was baked: corners, triangles, weights, and where the three versions of each body lie among them.
pub struct Body<'a> { pub name: &'a str, pub rest: &'a [Vec3; B], pub parts: [[usize; 4]; 3] }
/// Four sets of corners that share their triangles and weights.
#[derive(Default)] pub struct Closet { pub v: [Vec<V>; 4], pub i: Vec<u32>, pub w: Vec<[u8; 8]>, pub parts: [[usize; 4]; 3] }
fn normal(q: &V) -> Vec3 { Vec3::new((q.nm as u8 as i8) as f32, ((q.nm >> 8) as u8 as i8) as f32, ((q.nm >> 16) as u8 as i8) as f32).normalize_or_zero() }
fn smooth(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

/// `texel`: the colour of the picture of a sheet at a corner.
pub fn sew(b: &Body, v: &[V], i: &[u32], w: &[[u8; 8]], texel: &mut dyn FnMut(&V) -> [u8; 4]) -> Closet {
    let mut c = Closet::default(); let bone = |k: usize| { let q = &w[k]; q[(0..4).max_by_key(|j| q[4 + j]).unwrap()] }; let of = |k: usize| v[k].col as u8;
    // a spot of plain cloth and one of plain skin, to paint new sleeves and bare arms with
    let [vo, n, ..] = b.parts[1]; let mut spot = |slot: u8, hand: bool, at: f32| -> Option<(u32, u32)> { let l: Vec<usize> = (vo..vo + n).filter(|k| of(*k) == slot && (!hand || part(bone(*k)) == Part::Hand)).collect(); let mut l: Vec<(u32, usize)> = l.iter().step_by((l.len() / 60).max(1)).filter_map(|k| { let t = texel(&v[*k]); (t[3] > 250).then_some((t[0] as u32 * 2 + t[1] as u32 * 5 + t[2] as u32, *k)) }).collect(); l.sort(); let k = l.get((l.len() as f32 * at) as usize)?.1; Some((v[k].uv, v[k].col & 0xff00)) };
    let skin = spot(SKIN, true, 0.5); let cloth = [BOTTOM, TOP, JACKET].map(|s| spot(s, false, 0.8)); let plain = cloth[1].or(cloth[2]).or(cloth[0]);
    // a coat has no print: whoever has stars or stripes on the shirt gets plain cloth over it
    let shirt: Vec<bool> = (vo..vo + n).filter(|k| matches!(of(*k), TOP | JACKET)).step_by(9).map(|k| texel(&v[k])[3] < 235).collect(); let print = shirt.iter().filter(|p| **p).count() * 9 > shirt.len();
    for (g, [vo, n, io, m]) in b.parts.into_iter().enumerate() {
        let start = c.w.len(); let from = c.i.len(); let mut sum: HashMap<[i32; 3], Vec3> = HashMap::new(); let key = |p: [f32; 3]| p.map(|x| (x * 1000.0).round() as i32); for q in &v[vo..vo + n] { *sum.entry(key(q.pos)).or_default() += normal(q); }
        let mut seen: HashMap<(u32, Part), u32> = HashMap::new();
        for t in i[io..io + m].chunks_exact(3) { let mut votes = [0u32; B]; for k in t { let q = &w[vo + *k as usize]; for j in 0..4 { votes[q[j] as usize] += q[4 + j] as u32; } } let p = part((0..B).max_by_key(|k| votes[*k]).unwrap() as u8);
            for k in t { let at = *seen.entry((*k, p)).or_insert_with(|| { let q = &v[vo + *k as usize]; let slot = q.col as u8; let up = sum[&key(q.pos)].normalize_or(normal(q)); let near = 0.25 + 0.75 * smooth((b.rest[4].y - q.pos[1]) / 0.09);
                for l in 0..4 { let (s, out) = worn(b.name, l, p, slot); let mut q = *q; if s != slot { q.col = q.col & !0xff | s as u32; let paint = if s == SKIN { skin } else if slot == SKIN { if s == BOTTOM { cloth[0].or(plain) } else { plain } } else if s == COAT && print { plain } else { None }; if let Some((uv, sheet)) = paint { q.uv = uv; q.col = q.col & !0xff00 | sheet; } } if out != 0.0 { q.pos = (Vec3::from(q.pos) + up * out * if p == Part::Trunk { near } else { 1.0 }).to_array(); } c.v[l].push(q); }
                c.w.push(w[vo + *k as usize]); (c.w.len() - 1 - start) as u32 }); c.i.push(at); } }
        extras(b, g, start, plain.unwrap_or_default(), &mut c); c.parts[g] = [start, c.w.len() - start, from, c.i.len() - from];
    }
    c
}
/// A scarf, a wool hat and a straw one. Everybody has them; where they are not worn they are folded up into a point.
fn extras(b: &Body, grain: usize, start: usize, cloth: (u32, u32), c: &mut Closet) {
    let (cols, rows) = [(18, 6), (12, 4), (7, 3)][grain]; let body = c.v[3][start..].to_vec(); let (head, neck) = (b.rest[5], b.rest[4]); let whole = |k: u8| [k, 0, 0, 0, 255, 0, 0, 0]; let half = |a: u8, b: u8| [a, b, 0, 0, 150, 105, 0, 0];
    let mut sheet = |slot: u8, on: [bool; 4], w: [u8; 8], a: usize, b: usize, f: &dyn Fn(f32, f32) -> (Vec3, Vec3)| { let o = (c.w.len() - start) as u32; for r in 0..=b { for k in 0..=a { let (p, n) = f(k as f32 / a as f32, r as f32 / b as f32); for l in 0..4 { c.v[l].push(V { pos: if on[l] { p } else { head }.to_array(), nm: nm(n.normalize_or(Vec3::Y).to_array(), 30), col: slot as u32 | cloth.1, uv: cloth.0 }); } c.w.push(w); } } let s = a as u32 + 1; for r in 0..b as u32 { for k in 0..a as u32 { let q = o + r * s + k; c.i.extend([q, q + 1, q + s + 1, q, q + s + 1, q + s]); } } };
    // the head as it is under the hair: how high, and how wide above the brow
    let is = |k: &str| b.name.starts_with(k); let skull: Vec<Vec3> = body.iter().filter(|q| matches!(q.col as u8, SKIN | 2)).map(|q| Vec3::from(q.pos)).filter(|p| p.y > head.y + 0.09 && (p.x - head.x).abs() < 0.13 && p.z < head.z + 0.14).collect(); let top = skull.iter().map(|p| p.y).fold(head.y + 0.16, f32::max).min(head.y + 0.235); let mid = Vec3::new(head.x, head.y + 0.085, head.z + 0.010); let wide = |f: &dyn Fn(&Vec3) -> f32, lo: f32, hi: f32| skull.iter().map(f).fold(lo, f32::max).min(hi);
    let size = Vec3::new(wide(&|p| (p.x - head.x).abs(), 0.080, 0.104) + 0.007, top - mid.y + 0.012, wide(&|p| (p.z - mid.z).abs(), 0.095, 0.122) + 0.007); let hat = bald(b.name); let wool = [false, false, hat && is("teen"), hat]; let straw = [hat && !is("suit") && !is("runner"), false, false, false];
    let dome = |g: f32, e: f32, s: Vec3| { let n = Vec3::new(g.sin() * e.cos(), e.sin(), -g.cos() * e.cos()); (mid + n * s, n / s) }; let brim = |g: f32| 0.30 - 0.22 * (0.5 - 0.5 * g.cos());
    sheet(WOOL, wool, whole(5), cols, rows, &|a, r| { let g = a * TAU; let e = brim(g) + 0.18 + (1.39 - brim(g)) * r; let (p, n) = dome(g, e, size); (p + Vec3::Y * 0.018 * smooth(r * 1.6 - 0.6), n) });
    sheet(WOOL, wool, whole(5), cols, 2, &|a, r| { let g = a * TAU; let (p, n) = dome(g, brim(g) - 0.10 + 0.36 * r, size + Vec3::splat(0.007 + 0.004 * (1.0 - (r * 2.0 - 1.0).abs()))); (p, n) });
    let at = |r: f32, g: f32, y: f32| { let k = Vec3::new(size.x, 1.0, size.z); mid + Vec3::new(g.sin() * r, 0.0, -g.cos() * r) * k + Vec3::Y * (size.y * y + 0.010 * (g * 2.0).cos() * (r - 1.0)) };
    sheet(STRAW, straw, whole(5), cols, 3, &|a, r| { let g = a * TAU; let l = [(1.06, 0.30, Vec3::ZERO), (1.0, 1.02, Vec3::ZERO), (0.86, 1.10, Vec3::Y), (0.0, 1.07, Vec3::Y * 9.0)][(r * 3.0 + 0.5) as usize]; (at(l.0, g, l.1), Vec3::new(g.sin(), 0.15, -g.cos()) + l.2) }); sheet(STRAW, straw, whole(5), cols, 1, &|a, r| { let g = a * TAU; (at(1.02 + 0.80 * r, g, 0.32 - 0.07 * r), Vec3::Y) });
    // round the neck, over the collar, with one end down the front of the coat
    let round = body.iter().map(|q| Vec3::from(q.pos)).filter(|p| (p.y - neck.y - 0.02).abs() < 0.03 && (p.x - neck.x).abs() < 0.10); let (mut r, mut lo, mut hi) = (0.055f32, neck.z - 0.05, neck.z + 0.05); for (p, q) in round.zip(&body) { let _ = q; r = r.max((p.x - neck.x).abs().min(0.078)); lo = lo.min(p.z.max(neck.z - 0.095)); hi = hi.max(p.z.min(neck.z + 0.075)); }
    let scarf = [false, false, !is("runner") && !is("waiter") && !is("builder") && !is("sweeper") && !is("hijab") && !is("skater") && !is("hoodie") && !is("teen"), !is("runner") && !is("hijab") && !is("builder")]; let (z, dz) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    sheet(SCARF, scarf, half(4, 3), cols, rows + 1, &|a, q| { let (g, t) = (a * TAU, q * TAU); let fold = 1.0 + 0.10 * (g * 3.0 + 1.0).sin(); let n = Vec3::new(g.sin() * t.cos(), t.sin(), -g.cos() * t.cos()); let ring = Vec3::new(neck.x + g.sin() * (r + 0.020), neck.y + 0.030 + 0.012 * g.cos().min(0.0) * -1.0 - 0.012 * g.cos().max(0.0), z - g.cos() * (dz + 0.020)); (ring + n * Vec3::new(0.026, 0.040, 0.026) * fold, n) });
    let front = |x: f32, y: f32| body.iter().filter(|q| (q.pos[0] - x).abs() < 0.05 && (q.pos[1] - y).abs() < 0.045 && matches!(q.col as u8, SKIN | TOP | JACKET | COAT)).map(|q| q.pos[2]).fold(neck.z - 0.05, f32::min).max(neck.z - 0.24); let x = neck.x + 0.045; let deep: [f32; 5] = std::array::from_fn(|k| front(x, neck.y - 0.01 - 0.075 * k as f32)); let deep: [f32; 5] = std::array::from_fn(|k| if k == 0 { deep[0].min(deep[1] + 0.04) } else { deep[k].min(deep[k - 1] + 0.012) });
    sheet(SCARF, scarf, whole(3), 4, 4, &|a, q| { let k = (q * 4.0 + 0.5) as usize; let u = a * 2.0 - 1.0; let up = Vec3::new(u * 0.7, 0.0, -1.0); (Vec3::new(x + u * 0.040, neck.y - 0.005 - 0.075 * k as f32, deep[k] - 0.016 + 0.016 * u * u), up) });
}

#[cfg(test)] mod tests {
    use super::*;
    /// The bodies on the screen are written over in place, so that a change of clothes may change neither how many corners there are nor which belong together.
    #[test] fn all_wardrobes_have_the_same_corners() {
        let q = |x: f32, y: f32, slot: u32| V { pos: [x, y, 0.0], nm: nm([0.0, 0.0, -1.0], 30), col: slot, uv: 0 }; let v = vec![q(0.0, 1.0, 1), q(0.1, 1.0, 1), q(0.0, 1.1, 1), q(0.0, 1.0, 3), q(0.1, 1.0, 3), q(0.0, 1.1, 3)]; let i: Vec<u32> = (0..6).collect(); let w = vec![[8, 0, 0, 0, 255, 0, 0, 0]; 6]; let mut rest = [Vec3::ZERO; B]; rest[4].y = 1.5; rest[5].y = 1.6;
        let c = sew(&Body { name: "dad", rest: &rest, parts: [[0, 6, 0, 6]; 3] }, &v, &i, &w, &mut |_| [200, 200, 200, 255]); for l in &c.v { assert_eq!(l.len(), c.w.len()); } for [vo, n, io, m] in c.parts { assert!(vo + n <= c.w.len() && c.i[io..io + m].iter().all(|k| (*k as usize) < n)); }
        assert_eq!(c.v[MILD][0].col as u8, SKIN); assert_eq!(c.v[3][0].col as u8, COAT); assert_eq!(c.v[MILD][0].pos, v[0].pos);
    }
}
